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
export type Mode = 'week' | 'day';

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
}

export interface Status {
  settings: Settings;
  demo: boolean;
  autostart: boolean;
  version: string;
}
