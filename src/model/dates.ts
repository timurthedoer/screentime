import type { Language, Settings } from './types';

/** Calendar days are plain `YYYY-MM-DD` strings; UTC is only used for maths. */
export type Day = string;

const toUtc = (day: Day) => new Date(`${day}T00:00:00Z`);

export function today(now = new Date()): Day {
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`;
}

export function addDays(day: Day, count: number): Day {
  const date = toUtc(day);
  date.setUTCDate(date.getUTCDate() + count);
  return date.toISOString().slice(0, 10);
}

export const daysBetween = (from: Day, to: Day) =>
  Math.round((toUtc(to).getTime() - toUtc(from).getTime()) / 86_400_000);

export function startsOnSunday({ weekStart, language }: Pick<Settings, 'weekStart' | 'language'>) {
  return weekStart === 'auto' ? language === 'en' : weekStart === 'sunday';
}

export function weekStartOf(day: Day, sundayFirst: boolean): Day {
  const weekday = toUtc(day).getUTCDay();
  return addDays(day, -(sundayFirst ? weekday : (weekday + 6) % 7));
}

const locale = (language: Language) => (language === 'ru' ? 'ru-RU' : 'en-US');

export const formatDay = (day: Day, language: Language, options: Intl.DateTimeFormatOptions) =>
  new Intl.DateTimeFormat(locale(language), { ...options, timeZone: 'UTC' }).format(toUtc(day));

export const formatRange = (from: Day, to: Day, language: Language) =>
  new Intl.DateTimeFormat(locale(language), {
    day: 'numeric',
    month: 'long',
    timeZone: 'UTC',
  }).formatRange(toUtc(from), toUtc(to));

export const weekdayLetter = (day: Day, language: Language) =>
  formatDay(day, language, { weekday: 'narrow' }).toUpperCase();

export const formatTime = (date: Date) =>
  `${String(date.getHours()).padStart(2, '0')}:${String(date.getMinutes()).padStart(2, '0')}`;

export const capitalize = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);
