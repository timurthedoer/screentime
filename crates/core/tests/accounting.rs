use std::time::Duration;

use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Utc};
use chrono_tz::{America::New_York, Asia::Kolkata, Europe::Moscow, Tz};
use screentime_core::accounting::{Accountant, Config, Sample, Usage};

const fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

/// A simulated PC sampled once a second.
struct Pc {
    acc: Accountant<&'static str, Tz>,
    tz: Tz,
    wall: DateTime<Utc>,
    mono: Duration,
    idle: Duration,
    locked: bool,
    watching: bool,
    app: Option<&'static str>,
}

impl Pc {
    fn at(tz: Tz, (y, mo, d): (i32, u32, u32), (h, mi, s): (u32, u32, u32)) -> Self {
        let wall = tz
            .with_ymd_and_hms(y, mo, d, h, mi, s)
            .earliest()
            .unwrap()
            .with_timezone(&Utc);
        let mut pc = Self {
            acc: Accountant::new(Config::default(), tz),
            tz,
            wall,
            mono: secs(1000),
            idle: Duration::ZERO,
            locked: false,
            watching: false,
            app: Some("editor"),
        };
        pc.sample();
        pc
    }

    fn sample(&mut self) {
        self.acc.record(Sample {
            mono: self.mono,
            wall: self.wall,
            idle: self.idle,
            locked: self.locked,
            watching: self.watching,
            target: self.app,
        });
    }

    fn advance(&mut self, step: Duration) {
        self.mono += step;
        self.wall += TimeDelta::from_std(step).unwrap();
    }

    /// The user types or moves the mouse throughout.
    fn active(&mut self, seconds: u64) -> &mut Self {
        for _ in 0..seconds {
            self.advance(secs(1));
            self.idle = Duration::ZERO;
            self.sample();
        }
        self
    }

    /// Nobody touches the PC.
    fn hands_off(&mut self, seconds: u64) -> &mut Self {
        for _ in 0..seconds {
            self.advance(secs(1));
            self.idle += secs(1);
            self.sample();
        }
        self
    }

    fn switch(&mut self, app: Option<&'static str>) -> &mut Self {
        self.app = app;
        self.sample();
        self
    }

    fn lock(&mut self, locked: bool) -> &mut Self {
        self.locked = locked;
        self.sample();
        self
    }

    /// Wall clock moves on, the sleep-excluding monotonic clock does not.
    fn sleep(&mut self, seconds: u64) -> &mut Self {
        self.wall += TimeDelta::seconds(seconds as i64);
        self.idle += secs(seconds);
        self.sample();
        self
    }

    fn done(&mut self) -> Usage<&'static str> {
        self.acc.finish()
    }
}

fn total(usage: &Usage<&'static str>, app: &str) -> u64 {
    usage
        .iter()
        .filter(|(b, _)| b.target == app)
        .map(|(_, d)| d.as_secs())
        .sum()
}

fn bucket(usage: &Usage<&'static str>, app: &str, day: (i32, u32, u32), hour: u8) -> u64 {
    let day = NaiveDate::from_ymd_opt(day.0, day.1, day.2).unwrap();
    usage
        .iter()
        .filter(|(b, _)| b.target == app && b.day == day && b.hour == hour)
        .map(|(_, d)| d.as_secs())
        .sum()
}

const DAY: (i32, u32, u32) = (2026, 12, 29);

#[test]
fn counts_active_time() {
    let usage = Pc::at(Moscow, DAY, (10, 0, 0)).active(300).done();
    assert_eq!(total(&usage, "editor"), 300);
}

#[test]
fn switching_apps_splits_time_between_them() {
    let usage = Pc::at(Moscow, DAY, (10, 0, 0))
        .active(60)
        .switch(Some("browser"))
        .active(30)
        .switch(Some("editor"))
        .active(10)
        .done();
    assert_eq!(total(&usage, "editor"), 70);
    assert_eq!(total(&usage, "browser"), 30);
}

#[test]
fn interval_belongs_to_the_app_that_was_in_front_during_it() {
    let mut pc = Pc::at(Moscow, DAY, (10, 0, 0));
    pc.app = Some("browser");
    pc.active(1);
    let usage = pc.done();
    assert_eq!(total(&usage, "editor"), 1);
    assert_eq!(total(&usage, "browser"), 0);
}

#[test]
fn no_foreground_window_is_not_counted() {
    let usage = Pc::at(Moscow, DAY, (10, 0, 0))
        .active(10)
        .switch(None)
        .active(50)
        .switch(Some("editor"))
        .active(5)
        .done();
    assert_eq!(total(&usage, "editor"), 15);
    assert_eq!(usage.values().sum::<Duration>(), secs(15));
}

#[test]
fn short_pause_counts_once_the_user_is_back() {
    let usage = Pc::at(Moscow, DAY, (10, 0, 0))
        .active(10)
        .hands_off(100)
        .active(10)
        .done();
    assert_eq!(total(&usage, "editor"), 120);
}

#[test]
fn pause_is_not_reported_before_it_is_confirmed() {
    let mut pc = Pc::at(Moscow, DAY, (10, 0, 0));
    pc.active(10).hands_off(60);
    assert_eq!(total(&pc.acc.take(), "editor"), 10);
    pc.active(1);
    assert_eq!(total(&pc.acc.take(), "editor"), 61);
}

#[test]
fn going_idle_drops_the_whole_pause() {
    let usage = Pc::at(Moscow, DAY, (10, 0, 0))
        .active(10)
        .hands_off(1800)
        .active(5)
        .done();
    // The return interval itself still contains fresh input.
    assert_eq!(total(&usage, "editor"), 15);
}

#[test]
fn idle_threshold_is_configurable() {
    let mut pc = Pc::at(Moscow, DAY, (10, 0, 0));
    pc.acc.set_config(Config {
        idle_threshold: secs(600),
        ..Config::default()
    });
    let usage = pc.active(10).hands_off(500).active(1).done();
    assert_eq!(total(&usage, "editor"), 511);
}

#[test]
fn watching_a_video_counts_without_input() {
    let mut pc = Pc::at(Moscow, DAY, (20, 0, 0));
    pc.watching = true;
    let usage = pc.active(5).hands_off(1500).done();
    assert_eq!(total(&usage, "editor"), 1505);
}

#[test]
fn idle_starts_as_soon_as_the_video_ends() {
    let mut pc = Pc::at(Moscow, DAY, (20, 0, 0));
    pc.watching = true;
    pc.hands_off(600);
    pc.watching = false;
    let usage = pc.hands_off(900).done();
    assert_eq!(total(&usage, "editor"), 600);
}

#[test]
fn locked_screen_is_not_counted() {
    let usage = Pc::at(Moscow, DAY, (10, 0, 0))
        .active(20)
        .lock(true)
        .active(600)
        .lock(false)
        .active(7)
        .done();
    assert_eq!(total(&usage, "editor"), 27);
}

#[test]
fn locking_confirms_the_pause_before_it() {
    let usage = Pc::at(Moscow, DAY, (10, 0, 0))
        .hands_off(30)
        .lock(true)
        .hands_off(3600)
        .done();
    assert_eq!(total(&usage, "editor"), 30);
}

#[test]
fn playing_video_does_not_count_behind_the_lock_screen() {
    let mut pc = Pc::at(Moscow, DAY, (10, 0, 0));
    pc.watching = true;
    let usage = pc.active(10).lock(true).hands_off(300).done();
    assert_eq!(total(&usage, "editor"), 10);
}

#[test]
fn sleep_is_not_counted() {
    let usage = Pc::at(Moscow, DAY, (22, 0, 0))
        .active(60)
        .sleep(8 * 3600)
        .active(60)
        .done();
    assert_eq!(total(&usage, "editor"), 120);
    assert_eq!(bucket(&usage, "editor", DAY, 22), 60);
    assert_eq!(bucket(&usage, "editor", (2026, 12, 30), 6), 60);
}

#[test]
fn pause_right_before_sleep_is_kept() {
    let usage = Pc::at(Moscow, DAY, (22, 0, 0))
        .active(10)
        .hands_off(40)
        .sleep(3600)
        .done();
    assert_eq!(total(&usage, "editor"), 50);
}

#[test]
fn stalled_tracker_does_not_invent_time() {
    let mut pc = Pc::at(Moscow, DAY, (10, 0, 0));
    pc.active(10);
    pc.advance(secs(90));
    pc.sample();
    let usage = pc.active(10).done();
    assert_eq!(total(&usage, "editor"), 20);
}

#[test]
fn splits_at_the_hour() {
    let usage = Pc::at(Moscow, DAY, (10, 59, 30)).active(90).done();
    assert_eq!(bucket(&usage, "editor", DAY, 10), 30);
    assert_eq!(bucket(&usage, "editor", DAY, 11), 60);
}

#[test]
fn splits_inside_a_single_interval() {
    let mut pc = Pc::at(Moscow, DAY, (10, 59, 58));
    pc.advance(secs(4));
    pc.sample();
    let usage = pc.done();
    assert_eq!(bucket(&usage, "editor", DAY, 10), 2);
    assert_eq!(bucket(&usage, "editor", DAY, 11), 2);
}

#[test]
fn splits_at_local_midnight() {
    let usage = Pc::at(Moscow, (2026, 12, 31), (23, 59, 0))
        .active(180)
        .done();
    assert_eq!(bucket(&usage, "editor", (2026, 12, 31), 23), 60);
    assert_eq!(bucket(&usage, "editor", (2027, 1, 1), 0), 120);
}

#[test]
fn pause_confirmed_after_midnight_lands_on_both_days() {
    let usage = Pc::at(Moscow, (2026, 12, 31), (23, 59, 30))
        .hands_off(60)
        .active(1)
        .done();
    assert_eq!(bucket(&usage, "editor", (2026, 12, 31), 23), 30);
    assert_eq!(bucket(&usage, "editor", (2027, 1, 1), 0), 31);
}

#[test]
fn a_long_video_fills_every_hour_it_spans() {
    let mut pc = Pc::at(Moscow, DAY, (9, 30, 0));
    pc.watching = true;
    let usage = pc.hands_off(2 * 3600).done();
    assert_eq!(bucket(&usage, "editor", DAY, 9), 1800);
    assert_eq!(bucket(&usage, "editor", DAY, 10), 3600);
    assert_eq!(bucket(&usage, "editor", DAY, 11), 1800);
}

#[test]
fn half_hour_time_zones_use_local_hours() {
    let usage = Pc::at(Kolkata, DAY, (10, 59, 30)).active(60).done();
    assert_eq!(bucket(&usage, "editor", DAY, 10), 30);
    assert_eq!(bucket(&usage, "editor", DAY, 11), 30);
}

#[test]
fn spring_forward_skips_the_missing_hour() {
    let usage = Pc::at(New_York, (2026, 3, 8), (1, 59, 30))
        .active(60)
        .done();
    assert_eq!(bucket(&usage, "editor", (2026, 3, 8), 1), 30);
    assert_eq!(bucket(&usage, "editor", (2026, 3, 8), 2), 0);
    assert_eq!(bucket(&usage, "editor", (2026, 3, 8), 3), 30);
}

#[test]
fn clock_set_back_keeps_the_real_duration() {
    let mut pc = Pc::at(Moscow, DAY, (10, 30, 0));
    pc.active(10);
    pc.wall -= TimeDelta::minutes(20);
    let usage = pc.active(10).done();
    assert_eq!(total(&usage, "editor"), 20);
}

#[test]
fn clock_set_forward_adds_nothing_extra() {
    let mut pc = Pc::at(Moscow, DAY, (10, 30, 0));
    pc.active(10);
    pc.wall += TimeDelta::hours(3);
    let usage = pc.active(10).done();
    assert!(total(&usage, "editor") <= 20);
    assert_eq!(pc.tz, Moscow);
}

#[test]
fn take_returns_each_second_exactly_once() {
    let mut pc = Pc::at(Moscow, DAY, (10, 0, 0));
    let mut sum = 0;
    for _ in 0..20 {
        pc.active(7);
        sum += total(&pc.acc.take(), "editor");
    }
    sum += total(&pc.done(), "editor");
    assert_eq!(sum, 140);
}
