import type { Item, Row, WeekData } from '../model/types';

/**
 * The day shown in the design reference (8h 23m), read off the picture. Used by
 * the tests and by `npm run dev` in a browser to compare the chart with it.
 * Minutes per hour: social, entertainment, other, uncategorised.
 */
const HOURS: Record<number, [number, number, number, number]> = {
  0: [0.5, 0, 0, 5],
  6: [0, 0, 0, 35],
  7: [0, 0, 0, 30.5],
  8: [5, 0.5, 0, 3.5],
  9: [18.5, 0.3, 0.5, 2.7],
  10: [1.5, 7, 3.5, 12],
  11: [16, 0, 0, 3],
  12: [14.5, 6, 0, 1.5],
  13: [13.5, 14, 0, 15],
  14: [0.5, 22.6, 0, 0],
  15: [4.5, 13, 0, 8.5],
  16: [0.5, 2.5, 0, 34.5],
  17: [4.5, 5.5, 0, 2],
  18: [0.3, 3, 0, 17.7],
  19: [0, 0.3, 0.5, 46.2],
  20: [4.5, 0.3, 0, 31.2],
  21: [1, 1, 50, 5],
  22: [0, 8, 15.5, 11],
};

const item = (id: number, name: string, category: Item['category']): Item => ({
  id,
  kind: 'app',
  key: `${name.toLowerCase()}.exe`,
  name,
  category,
  defaultCategory: category,
  hasIcon: false,
});

export const REFERENCE_TODAY = '2024-12-29';

export const referenceWeek: WeekData = {
  start: REFERENCE_TODAY,
  rows: Object.entries(HOURS).flatMap(([hour, minutes]) =>
    minutes.map((m, slot): Row => [0, Number(hour), slot + 1, 0, Math.round(m * 60_000)]),
  ),
  items: [
    item(1, 'Telegram', 'social'),
    item(2, 'Spotify', 'entertainment'),
    item(3, 'Explorer', 'other'),
    item(4, 'Unknown', null),
  ],
  previousTotalMs: 0,
  firstDay: REFERENCE_TODAY,
};
