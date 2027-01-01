import { ArrowDown, ArrowUp, ChevronLeft, ChevronRight } from 'lucide-react';
import { AnimatePresence, motion } from 'motion/react';
import { useEffect, useMemo, useState } from 'react';
import { api } from '../api';
import { Categories } from '../components/Categories';
import { Chart, type Column } from '../components/Chart';
import { Duration, Segmented } from '../components/controls';
import { MostUsed } from '../components/MostUsed';
import { categoryName, formatDuration, useLocale } from '../i18n';
import {
  addDays,
  capitalize,
  daysBetween,
  formatDay,
  formatRange,
  formatTime,
  startsOnSunday,
  weekdayLetter,
  weekStartOf,
  type Day,
} from '../model/dates';
import { buildView, niceMax, type View } from '../model/stats';
import type { Category, Item, Mode, Settings } from '../model/types';
import { currentDay, useWeek } from '../useWeek';

const HOUR = 3_600_000;

interface Props {
  settings: Settings;
  demo: boolean;
  animated: boolean;
}

export function Statistics({ settings, demo, animated }: Props) {
  const { t, language } = useLocale();
  const [mode, setMode] = useState<Mode>('day');
  const [date, setDate] = useState<Day>(currentDay);
  const [direction, setDirection] = useState(1);
  const [filter, setFilter] = useState<Category | null | undefined>(undefined);

  const start = weekStartOf(date, startsOnSunday(settings));
  const { week, today, updatedAt, failed, reload } = useWeek(start, demo);
  const dayIndex = daysBetween(start, date);
  const view = useMemo(
    () => week && buildView(week, mode, dayIndex, today),
    [week, mode, dayIndex, today],
  );

  const span = mode === 'day' ? 1 : 7;
  const earliest = week?.firstDay ?? today;
  const canGoBack = mode === 'day' ? date > earliest : start > earliest;
  const canGoForward = mode === 'day' ? date < today : addDays(start, 7) <= today;

  const go = (next: Day) => {
    setDirection(next < date ? -1 : 1);
    setDate(next > today ? today : next);
    setFilter(undefined);
  };
  const back = () => canGoBack && go(addDays(date, -span));
  const forward = () => canGoForward && go(addDays(date, span));

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.target as HTMLElement).closest('[role=menu], [role=radiogroup]')) return;
      if (event.key === 'ArrowLeft') back();
      if (event.key === 'ArrowRight') forward();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  const setCategory = async (item: Item, category: Category | null) => {
    await api.setCategory(item.id, category);
    await reload();
  };

  const period = mode === 'day' ? dayName(date, today) : weekName(start, today);
  function dayName(day: Day, now: Day) {
    const text = formatDay(day, language, { day: 'numeric', month: 'long' });
    const ago = daysBetween(day, now);
    const prefix =
      ago === 0
        ? t.today
        : ago === 1
          ? t.yesterday
          : capitalize(formatDay(day, language, { weekday: 'long' }));
    return `${prefix}, ${text}`;
  }
  function weekName(from: Day, now: Day) {
    const weeksAgo = Math.floor(daysBetween(from, now) / 7);
    const range = formatRange(from, addDays(from, 6), language);
    return weeksAgo === 0
      ? `${t.thisWeek}, ${range}`
      : weeksAgo === 1
        ? `${t.lastWeek}, ${range}`
        : range;
  }

  return (
    <div className="page statistics">
      <header className="page-header">
        <h1>{t.statistics}</h1>
        <div className="period">
          <button
            type="button"
            className="round"
            onClick={back}
            disabled={!canGoBack}
            aria-label={mode === 'day' ? t.previousDay : t.previousWeek}
          >
            <ChevronLeft size={18} />
          </button>
          <button
            type="button"
            className="period-name"
            onClick={() => go(today)}
            disabled={date === today}
            title={date === today ? undefined : t.toToday}
          >
            <AnimatePresence initial={false} mode="popLayout" custom={direction}>
              <motion.span
                key={period}
                custom={direction}
                variants={{
                  enter: (d: number) => ({ opacity: 0, x: d * 28 }),
                  shown: { opacity: 1, x: 0 },
                  leave: (d: number) => ({ opacity: 0, x: d * -28 }),
                }}
                initial="enter"
                animate="shown"
                exit="leave"
                transition={{ type: 'spring', stiffness: 420, damping: 38 }}
              >
                {period}
              </motion.span>
            </AnimatePresence>
          </button>
          <button
            type="button"
            className="round"
            onClick={forward}
            disabled={!canGoForward}
            aria-label={mode === 'day' ? t.nextDay : t.nextWeek}
          >
            <ChevronRight size={18} />
          </button>
        </div>
        <Segmented
          label={t.screenTime}
          value={mode}
          onChange={setMode}
          options={[
            { value: 'week', label: t.week },
            { value: 'day', label: t.day },
          ]}
        />
      </header>

      {failed && <p className="error">{t.failed}</p>}

      {view && (
        <div className="columns">
          <div className="column-left">
            <ChartCard
              view={view}
              mode={mode}
              start={start}
              dayIndex={dayIndex}
              today={today}
              heading={mode === 'day' ? period : t.dailyAverage}
              animated={animated}
              onPickDay={(index) => {
                go(addDays(start, index));
                setMode('day');
              }}
            />
            <p className="updated">{updatedAt && t.updatedAt(formatTime(updatedAt))}</p>
            {view.categories.length > 0 && (
              <Categories
                categories={view.categories}
                total={view.total}
                selected={filter}
                onSelect={setFilter}
              />
            )}
          </div>
          <MostUsed
            entries={view.entries}
            filter={filter}
            onSetCategory={(item, category) => void setCategory(item, category)}
          />
        </div>
      )}
    </div>
  );
}

interface ChartCardProps {
  view: View;
  mode: Mode;
  start: Day;
  dayIndex: number;
  today: Day;
  heading: string;
  animated: boolean;
  onPickDay: (index: number) => void;
}

function ChartCard(props: ChartCardProps) {
  const { view, mode, start, dayIndex, today, heading, animated, onPickDay } = props;
  const { t, language } = useLocale();

  const leaders = view.categories.filter((c) => c.slot < 3);
  const names = [0, 1, 2].map((slot) => {
    const leader = leaders.find((c) => c.slot === slot);
    return leader ? categoryName(t, leader.id) : '';
  });
  names.push(t.rest);

  const max = niceMax(Math.max(view.average, ...view.days.map((d) => d.reduce((a, b) => a + b))));
  const scaleLabel = (ms: number) =>
    ms >= HOUR || ms === 0 ? shortLabel(ms / HOUR, t.h) : shortLabel(ms / 60_000, t.m);
  const gap = language === 'ru' ? '\u00a0' : '';
  function shortLabel(value: number, unit: string) {
    return value === 0 ? '0' : `${value}${gap}${unit}`;
  }

  const days: Column[] = view.days.map((stack, index) => {
    const day = addDays(start, index);
    return {
      stack,
      label: weekdayLetter(day, language),
      title: capitalize(
        formatDay(day, language, { weekday: 'long', day: 'numeric', month: 'long' }),
      ),
      dimmed: mode === 'day' && index !== dayIndex,
      current: mode === 'day' && index === dayIndex,
      disabled: day > today,
    };
  });
  const hours: Column[] = view.hours.map((stack, hour) => ({
    stack,
    label: hour % 6 === 0 ? String(hour).padStart(2, '0') : '',
    title: `${String(hour).padStart(2, '0')}:00 – ${String(hour + 1).padStart(2, '0')}:00`,
  }));

  return (
    <section className="card chart-card">
      <p className="chart-heading">{heading}</p>
      <div className="chart-total">
        <Duration ms={mode === 'day' ? view.total : view.average} animated={animated} />
        <AnimatePresence>
          {mode === 'week' && view.change !== null && <Change value={view.change} />}
        </AnimatePresence>
      </div>

      <Chart
        kind="days"
        columns={days}
        max={max}
        average={view.average}
        ticks={[
          { at: 0, label: '0' },
          { at: 0.5, label: scaleLabel(max / 2) },
          { at: 1, label: scaleLabel(max) },
        ]}
        names={names}
        summary={`${t.screenTime}, ${t.week}`}
        onPick={onPickDay}
      />

      <AnimatePresence initial={false}>
        {mode === 'day' && (
          <motion.div
            key="hours"
            className="collapsible"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: 'auto', opacity: 1, transitionEnd: { overflow: 'visible' } }}
            exit={{ height: 0, opacity: 0, overflow: 'hidden' }}
            transition={{ type: 'spring', stiffness: 260, damping: 32, opacity: { duration: 0.2 } }}
          >
            <Chart
              kind="hours"
              columns={hours}
              max={HOUR}
              ticks={[
                { at: 0, label: '0' },
                { at: 0.5, label: shortLabel(30, t.m) },
                { at: 1, label: shortLabel(60, t.m) },
              ]}
              names={names}
              summary={`${t.screenTime}, ${t.day}`}
            />
          </motion.div>
        )}
      </AnimatePresence>

      <div className="legend" data-full={leaders.length === 3}>
        <AnimatePresence initial={false} mode="popLayout">
          {leaders.map((leader) => (
            <motion.div
              key={leader.id}
              layout="position"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0, transition: { duration: 0.1 } }}
              transition={{ duration: 0.25 }}
            >
              <span data-slot={leader.slot}>{categoryName(t, leader.id)}</span>
              <Duration ms={leader.ms} animated={animated} />
            </motion.div>
          ))}
        </AnimatePresence>
      </div>

      <AnimatePresence initial={false}>
        {mode === 'week' && (
          <motion.div
            key="total"
            className="collapsible"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: 'auto', opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={{ type: 'spring', stiffness: 260, damping: 32 }}
          >
            <div className="week-total">
              <span>{t.weekTotal}</span>
              <span>{formatDuration(view.total, t)}</span>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </section>
  );
}

function Change({ value }: { value: number }) {
  const { t } = useLocale();
  const percent = Math.round(Math.abs(value) * 100);
  const up = value > 0;
  return (
    <motion.span
      className="change"
      initial={{ opacity: 0, x: 8 }}
      animate={{ opacity: 1, x: 0 }}
      exit={{ opacity: 0, transition: { duration: 0.1 } }}
    >
      {percent > 0 && <i>{up ? <ArrowUp size={11} /> : <ArrowDown size={11} />}</i>}
      {percent === 0 ? t.changeNone : up ? t.changeUp(percent) : t.changeDown(percent)}
    </motion.span>
  );
}
