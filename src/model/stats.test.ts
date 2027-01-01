import { describe, expect, it } from 'vitest';
import { REFERENCE_TODAY, referenceWeek } from '../dev/referenceWeek';
import { addDays, startsOnSunday, today, weekStartOf } from './dates';
import { buildView, niceMax, stackTotal } from './stats';
import type { Item, Row, WeekData } from './types';

const H = 3_600_000;
const M = 60_000;

const item = (id: number, kind: Item['kind'], category: Item['category']): Item => ({
  id,
  kind,
  key: String(id),
  name: `#${id}`,
  category,
  defaultCategory: category,
  hasIcon: false,
});

const EDGE = 1;
const YOUTUBE = 2;
const VK = 3;
const WORD = 4;
const DOTA = 5;
const UNKNOWN = 6;

const week = (rows: Row[], extra: Partial<WeekData> = {}): WeekData => ({
  start: '2026-12-28',
  rows,
  items: [
    item(EDGE, 'app', null),
    item(YOUTUBE, 'site', 'entertainment'),
    item(VK, 'site', 'social'),
    item(WORD, 'app', 'productivity'),
    item(DOTA, 'app', 'games'),
    item(UNKNOWN, 'app', null),
  ],
  previousTotalMs: 0,
  firstDay: '2026-12-01',
  ...extra,
});

const rows: Row[] = [
  [0, 9, WORD, 0, 50 * M],
  [0, 10, EDGE, YOUTUBE, 30 * M],
  [1, 9, EDGE, YOUTUBE, 40 * M],
  [1, 9, EDGE, 0, 5 * M],
  [1, 20, EDGE, VK, 20 * M],
  [1, 21, DOTA, 0, 10 * M],
  [1, 22, UNKNOWN, 0, 55 * M],
];

describe('buildView', () => {
  it('reproduces the reference day', () => {
    const view = buildView(referenceWeek, 'day', 0, REFERENCE_TODAY);
    expect(Math.floor(view.total / M)).toBe(8 * 60 + 23);
    expect(view.categories.map((c) => [c.id, Math.floor(c.ms / M), c.slot])).toEqual([
      [null, 264, 3],
      ['social', 85, 0],
      ['entertainment', 84, 1],
      ['other', 70, 2],
    ]);
    expect(niceMax(view.average)).toBe(10 * H);
  });

  it('limits hours, totals and lists to the chosen day', () => {
    const view = buildView(week(rows), 'day', 1, '2026-12-30');
    expect(view.total).toBe(130 * M);
    expect(stackTotal(view.hours[9]!)).toBe(45 * M);
    expect(view.hours[10]).toEqual([0, 0, 0, 0]);
    expect(view.entries.all[0]).toMatchObject({ item: { id: UNKNOWN }, ms: 55 * M, slot: 3 });
  });

  it('counts a site once, and in full for its browser in the app list', () => {
    const { entries, total } = buildView(week(rows), 'week', 0, '2026-12-30');
    const sum = (list: { ms: number }[]) => list.reduce((s, e) => s + e.ms, 0);
    expect(sum(entries.all)).toBe(total);
    expect(sum(entries.apps)).toBe(total);
    expect(entries.all.find((e) => e.item.id === EDGE)?.ms).toBe(5 * M);
    expect(entries.apps.find((e) => e.item.id === EDGE)?.ms).toBe(95 * M);
    expect(entries.sites.map((e) => e.item.id)).toEqual([YOUTUBE, VK]);
  });

  it('colours only the three biggest categories and never the uncategorised rest', () => {
    const view = buildView(week(rows), 'week', 0, '2026-12-30');
    expect(Object.fromEntries(view.categories.map((c) => [c.id ?? 'none', c.slot]))).toEqual({
      entertainment: 0,
      none: 3,
      productivity: 1,
      social: 2,
      games: 3,
    });
    expect(view.days[1]).toEqual([40 * M, 0, 20 * M, 70 * M]);
  });

  it('averages over the days that have passed', () => {
    const total = 210 * M;
    expect(buildView(week(rows), 'week', 0, '2026-12-30').average).toBe(total / 3);
    expect(buildView(week(rows), 'week', 0, '2027-01-20').average).toBe(total / 7);
    const fresh = week(rows, { firstDay: '2026-12-29' });
    expect(buildView(fresh, 'week', 0, '2026-12-30').average).toBe(total / 2);
  });

  it('compares daily averages with the week before', () => {
    const data = week(rows, { previousTotalMs: 7 * 35 * M });
    expect(buildView(data, 'week', 0, '2026-12-30').change).toBeCloseTo(1);
    expect(buildView(week(rows), 'week', 0, '2026-12-30').change).toBeNull();
  });

  it('copes with an empty week', () => {
    const view = buildView(week([]), 'week', 0, '2026-12-30');
    expect(view).toMatchObject({ total: 0, average: 0, change: null, categories: [] });
  });
});

describe('dates', () => {
  it('finds the start of the week for both conventions', () => {
    expect(weekStartOf('2027-01-01', false)).toBe('2026-12-28');
    expect(weekStartOf('2027-01-01', true)).toBe('2026-12-27');
    expect(weekStartOf('2026-12-27', false)).toBe('2026-12-21');
    expect(weekStartOf('2026-12-27', true)).toBe('2026-12-27');
  });

  it('follows the language unless a start is chosen', () => {
    expect(startsOnSunday({ weekStart: 'auto', language: 'ru' })).toBe(false);
    expect(startsOnSunday({ weekStart: 'auto', language: 'en' })).toBe(true);
    expect(startsOnSunday({ weekStart: 'monday', language: 'en' })).toBe(false);
  });

  it('uses the local calendar day', () => {
    expect(today(new Date(2026, 11, 31, 23, 59))).toBe('2026-12-31');
    expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
  });
});

describe('niceMax', () => {
  it('rounds up to an even scale', () => {
    expect(niceMax(0)).toBe(10 * M);
    expect(niceMax(5.9 * H)).toBe(6 * H);
    expect(niceMax(8.4 * H)).toBe(10 * H);
    expect(niceMax(30 * H)).toBe(24 * H);
  });
});
