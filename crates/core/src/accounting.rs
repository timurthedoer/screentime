//! Turns periodic samples of "what is in the foreground" into active time.
//!
//! Time is attributed backwards: the interval between two samples belongs to
//! whatever was in the foreground at the first one. An interval without input is
//! held as *pending* and is only counted once the user proves to be present
//! (next input, lock, app switch by the user, a playing video). If the idle
//! threshold passes first, the pending time is dropped, so an abandoned PC adds
//! nothing, not even the minutes before the threshold.

use std::collections::BTreeMap;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Timelike, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// No input for this long means the user has left.
    pub idle_threshold: Duration,
    /// Two samples further apart than this are not joined (sleep, hang).
    pub max_gap: Duration,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            idle_threshold: Duration::from_secs(120),
            max_gap: Duration::from_secs(5),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Sample<K> {
    /// Monotonic clock that does not advance while the PC sleeps.
    pub mono: Duration,
    pub wall: DateTime<Utc>,
    /// Time since the last keyboard or mouse input.
    pub idle: Duration,
    /// Session locked, switched away or showing a screen saver.
    pub locked: bool,
    /// Something is being watched in the foreground, so no input is expected.
    pub watching: bool,
    pub target: Option<K>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Bucket<K> {
    pub day: NaiveDate,
    pub hour: u8,
    pub target: K,
}

#[derive(Debug, Clone)]
struct Span<K> {
    start: DateTime<Utc>,
    len: Duration,
    target: K,
}

pub type Usage<K> = BTreeMap<Bucket<K>, Duration>;

pub struct Accountant<K, Tz: TimeZone> {
    config: Config,
    tz: Tz,
    prev: Option<Sample<K>>,
    pending: Vec<Span<K>>,
    committed: Usage<K>,
}

impl<K: Clone + Ord, Tz: TimeZone> Accountant<K, Tz> {
    pub fn new(config: Config, tz: Tz) -> Self {
        Self {
            config,
            tz,
            prev: None,
            pending: Vec::new(),
            committed: BTreeMap::new(),
        }
    }

    pub fn set_config(&mut self, config: Config) {
        self.config = config;
    }

    pub fn record(&mut self, sample: Sample<K>) {
        let Some(prev) = self.prev.replace(sample.clone()) else {
            return;
        };

        let elapsed = sample.mono.saturating_sub(prev.mono);
        let wall_elapsed = (sample.wall - prev.wall).to_std().unwrap_or_default();
        let slept = wall_elapsed.saturating_sub(elapsed) > self.config.max_gap;
        if elapsed > self.config.max_gap || slept {
            // The user was still within the idle threshold when the PC went to
            // sleep, so what was pending is real usage; the gap itself is not.
            self.commit_pending();
            return;
        }

        if prev.locked || sample.locked {
            self.commit_pending();
            return;
        }

        let had_input = sample.idle < elapsed;
        let is_idle = sample.idle >= self.config.idle_threshold;

        if is_idle && !sample.watching {
            self.pending.clear();
            return;
        }

        if let Some(target) = prev.target {
            // Anchored to the current wall clock: if the clock was adjusted in
            // between, the length still comes from the monotonic clock.
            let start = sample.wall - TimeDelta::from_std(elapsed).unwrap_or_default();
            self.push_pending(Span {
                start,
                len: elapsed,
                target,
            });
        }

        if had_input || is_idle {
            self.commit_pending();
        }
    }

    /// Confirmed time that has not been handed over yet.
    pub fn snapshot(&self) -> Usage<K> {
        self.committed.clone()
    }

    /// Hands over everything confirmed since the last call.
    pub fn take(&mut self) -> Usage<K> {
        std::mem::take(&mut self.committed)
    }

    /// Call on exit: the user was present a moment ago.
    pub fn finish(&mut self) -> Usage<K> {
        self.commit_pending();
        self.prev = None;
        self.take()
    }

    fn push_pending(&mut self, span: Span<K>) {
        if let Some(last) = self.pending.last_mut() {
            let end = last.start + TimeDelta::from_std(last.len).unwrap_or_default();
            if last.target == span.target && end == span.start {
                last.len += span.len;
                return;
            }
        }
        self.pending.push(span);
    }

    fn commit_pending(&mut self) {
        for span in std::mem::take(&mut self.pending) {
            for (day, hour, len) in split_by_hour(&self.tz, span.start, span.len) {
                *self
                    .committed
                    .entry(Bucket {
                        day,
                        hour,
                        target: span.target.clone(),
                    })
                    .or_default() += len;
            }
        }
    }
}

/// Splits a span at local hour boundaries, which includes midnight.
fn split_by_hour<Tz: TimeZone>(
    tz: &Tz,
    mut start: DateTime<Utc>,
    mut len: Duration,
) -> Vec<(NaiveDate, u8, Duration)> {
    const HOUR: Duration = Duration::from_secs(3600);
    let mut parts = Vec::new();
    while !len.is_zero() {
        let local = start.with_timezone(tz);
        // `nanosecond` can exceed a second during a leap second.
        let into_hour = Duration::new(
            u64::from(local.minute() * 60 + local.second()),
            local.nanosecond().min(999_999_999),
        );
        let part = len.min(HOUR - into_hour);
        parts.push((local.date_naive(), local.hour() as u8, part));
        start += TimeDelta::from_std(part).unwrap_or_default();
        len -= part;
    }
    parts
}
