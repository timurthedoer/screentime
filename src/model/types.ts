export const CATEGORIES = [
  'social',
  'entertainment',
  'games',
  'productivity',
  'development',
  'creativity',
  'education',
  'reading',
  'shopping',
  'other',
] as const;

export type Category = (typeof CATEGORIES)[number];
export type Language = 'ru' | 'en';
export type Theme = 'light' | 'dark' | 'system';
export type Mode = 'week' | 'day';
export type LimitKind = 'app' | 'site' | 'category';

export interface Item {
  id: number;
  kind: 'app' | 'site';
  key: string;
  name: string;
  /** `null` means uncategorised. */
  category: Category | null;
  defaultCategory: Category | null;
  hasIcon: boolean;
}

/** Day offset within the week, hour, app id, site id (0 = none), milliseconds. */
export type Row = [day: number, hour: number, app: number, site: number, ms: number];

export interface WeekData {
  start: string;
  rows: Row[];
  items: Item[];
  previousTotalMs: number;
  firstDay: string | null;
}

export interface Settings {
  language: Language;
  weekStart: 'auto' | 'monday' | 'sunday';
  idleMinutes: number;
  countVideo: boolean;
  reduceMotion: boolean;
  welcomeDone: boolean;
  trayHintShown: boolean;
  theme: Theme;
}

export interface Status {
  settings: Settings;
  demo: boolean;
  autostart: boolean;
  version: string;
  hasPassword: boolean;
}

export interface Limit {
  id: number;
  kind: LimitKind;
  itemId: number | null;
  category: Category | null;
  uncategorised: boolean;
  minutes: number;
}

export interface LimitStatus {
  limit: Limit;
  name: string;
  usedMs: number;
  extraMs: number;
}

export interface BlockView {
  active: boolean;
  limitId: number;
  name: string;
  kind: string;
  waitRemainingMs: number;
  waitReady: boolean;
  extraMinutes: number;
  hasPassword: boolean;
  language: Language;
  theme: Theme;
  reduceMotion: boolean;
}
