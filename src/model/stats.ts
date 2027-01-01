import { addDays, daysBetween, type Day } from './dates';
import type { Category, Item, Mode, WeekData } from './types';

const HOUR = 3_600_000;
const MINUTE = 60_000;

/**
 * Milliseconds for the three leading categories, bottom to top, then everything
 * else. Colours belong to the position, as in the reference: the biggest
 * category is always blue, the second cyan, the third orange, the rest grey.
 */
export type Stack = [number, number, number, number];

export const stackTotal = (stack: Stack) => stack[0] + stack[1] + stack[2] + stack[3];

export interface CategoryTotal {
  id: Category | null;
  ms: number;
  /** 0-2 for the coloured categories, 3 for grey. */
  slot: number;
}

export interface Entry {
  item: Item;
  ms: number;
  slot: number;
}

export interface Entries {
  all: Entry[];
  apps: Entry[];
  sites: Entry[];
}

export interface View {
  total: number;
  average: number;
  /** Change of the daily average against the week before, e.g. 0.35. */
  change: number | null;
  categories: CategoryTotal[];
  days: Stack[];
  hours: Stack[];
  entries: Entries;
}

export function buildView(week: WeekData, mode: Mode, dayIndex: number, today: Day): View {
  const items = new Map(week.items.map((item) => [item.id, item]));
  const inPeriod = (day: number) => mode === 'week' || day === dayIndex;

  const byCategory = new Map<Category | null, number>();
  for (const [day, , app, site, ms] of week.rows) {
    if (!inPeriod(day)) continue;
    const category = items.get(site || app)?.category ?? null;
    byCategory.set(category, (byCategory.get(category) ?? 0) + ms);
  }
  const ranked = [...byCategory].sort((a, b) => b[1] - a[1]);
  const leaders = ranked.filter(([id]) => id !== null).slice(0, 3);
  const slotOf = (id: Category | null) => {
    const slot = leaders.findIndex(([leader]) => leader === id);
    return slot < 0 ? 3 : slot;
  };

  const days = emptyStacks(7);
  const hours = emptyStacks(24);
  const all = new Map<number, number>();
  const apps = new Map<number, number>();
  const sites = new Map<number, number>();
  const add = (map: Map<number, number>, id: number, ms: number) =>
    map.set(id, (map.get(id) ?? 0) + ms);

  let total = 0;
  let weekTotal = 0;
  for (const [day, hour, app, site, ms] of week.rows) {
    weekTotal += ms;
    const slot = slotOf(items.get(site || app)?.category ?? null);
    days[day]![slot]! += ms;
    if (!inPeriod(day)) continue;
    total += ms;
    hours[hour]![slot]! += ms;
    add(all, site || app, ms);
    add(apps, app, ms);
    if (site) add(sites, site, ms);
  }

  const toEntries = (map: Map<number, number>): Entry[] =>
    [...map]
      .flatMap(([id, ms]) => {
        const item = items.get(id);
        return item ? [{ item, ms, slot: slotOf(item.category) }] : [];
      })
      .sort((a, b) => b.ms - a.ms || a.item.id - b.item.id);

  const average = weekTotal / trackedDays(week, week.start, today);
  const previousStart = addDays(week.start, -7);
  const previousAverage = week.previousTotalMs / trackedDays(week, previousStart, today);

  return {
    total,
    average,
    change: previousAverage > 0 ? average / previousAverage - 1 : null,
    categories: ranked.map(([id, ms]) => ({ id, ms, slot: slotOf(id) })),
    days,
    hours,
    entries: { all: toEntries(all), apps: toEntries(apps), sites: toEntries(sites) },
  };
}

/** Days of the week that count towards the average: tracked and not ahead. */
function trackedDays(week: WeekData, start: Day, today: Day): number {
  const elapsed = Math.min(7, daysBetween(start, today) + 1);
  const untracked = week.firstDay ? Math.max(0, daysBetween(start, week.firstDay)) : 0;
  return Math.max(1, elapsed - untracked);
}

const emptyStacks = (count: number) =>
  Array.from({ length: count }, (): Stack => [0, 0, 0, 0]);

/** Top of the weekly chart. Half of it is labelled, so both are round numbers. */
export function niceMax(ms: number): number {
  const steps = [
    10 * MINUTE,
    20 * MINUTE,
    40 * MINUTE,
    ...[1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 24].map((h) => h * HOUR),
  ];
  return steps.find((step) => ms <= step) ?? 24 * HOUR;
}
