import { createContext, useContext } from 'react';
import type { Category, Language } from './model/types';

const ru = {
  statistics: 'Статистика',
  settings: 'Настройки',
  week: 'Неделя',
  day: 'День',
  today: 'Сегодня',
  yesterday: 'Вчера',
  thisWeek: 'Эта неделя',
  lastWeek: 'Прошлая неделя',
  toToday: 'К сегодняшнему дню',
  previousDay: 'Предыдущий день',
  nextDay: 'Следующий день',
  previousWeek: 'Предыдущая неделя',
  nextWeek: 'Следующая неделя',
  screenTime: 'Экранное время',
  dailyAverage: 'В среднем за день',
  weekTotal: 'Всего за неделю',
  avg: 'сред.',
  h: 'ч',
  m: 'мин',
  changeUp: (p: number) => `на ${p}% больше, чем неделей раньше`,
  changeDown: (p: number) => `на ${p}% меньше, чем неделей раньше`,
  changeNone: 'как неделей раньше',
  updatedAt: (time: string) => `Обновлено сегодня в ${time}`,
  categories: 'Категории',
  allCategories: 'Все категории',
  mostUsed: 'Чаще всего',
  all: 'Все',
  apps: 'Приложения',
  sites: 'Сайты',
  site: 'Сайт',
  app: 'Приложение',
  rest: 'Остальное',
  uncategorised: 'Без категории',
  changeCategory: 'Изменить категорию',
  byDefault: 'по умолчанию',
  showAll: (n: number) => `Показать все (${n})`,
  showLess: 'Свернуть',
  nothingYet: 'Здесь пока пусто',
  nothingYetHint: 'За этот период нет активного времени.',
  failed: 'Не удалось загрузить данные.',
  demo: 'Демо-данные',
  demoNote: 'Это выдуманные данные. Ваш настоящий учёт идёт отдельно.',
  demoOff: 'Выключить демо',
  localNote: 'Данные хранятся только на этом компьютере',
  welcome: 'Учёт уже идёт',
  welcomeText:
    'Screentime считает время в приложениях и на сайтах, пока вы за компьютером. Если закрыть окно, программа останется в трее, у часов.',
  welcomeDemo: 'Посмотреть на демо-данных',
  welcomeDone: 'Понятно',
  general: 'Общие',
  language: 'Язык',
  languageHint: 'Ваш родной язык. Он понадобится и для заданий на перевод.',
  weekStart: 'Первый день недели',
  auto: 'Авто',
  monday: 'Понедельник',
  sunday: 'Воскресенье',
  tracking: 'Учёт времени',
  idle: 'Считать, что я отошёл, через',
  idleHint: 'Без мыши и клавиатуры. Вся пауза не попадёт в статистику.',
  video: 'Учитывать просмотр видео',
  videoHint: 'Время идёт и без мыши, если видео или игра на весь экран либо со звуком.',
  system: 'Система',
  autostart: 'Запускать вместе с Windows',
  autostartHint: 'Откроется сразу в трее, без окна.',
  reduceMotion: 'Меньше анимации',
  reduceMotionHint: 'Настройка Windows «Эффекты анимации» тоже учитывается.',
  demoHint: 'Пять недель выдуманной статистики. Настоящие данные не меняются.',
  privacy: 'Приватность',
  privacyText:
    'Всё хранится в файле на этом компьютере. Программа не отправляет данные в интернет. Сохраняется только домен сайта и время по часам: без адресов страниц, заголовков окон и поисковых запросов. Сайты в приватных окнах тоже учитываются.',
  version: 'Версия',
  category: {
    social: 'Общение',
    entertainment: 'Развлечения',
    games: 'Игры',
    productivity: 'Работа и дела',
    development: 'Разработка',
    creativity: 'Творчество',
    education: 'Образование',
    reading: 'Чтение и новости',
    shopping: 'Покупки',
    other: 'Другое',
  } satisfies Record<Category, string>,
};

export type Strings = typeof ru;

const en: Strings = {
  statistics: 'Statistics',
  settings: 'Settings',
  week: 'Week',
  day: 'Day',
  today: 'Today',
  yesterday: 'Yesterday',
  thisWeek: 'This week',
  lastWeek: 'Last week',
  toToday: 'Go to today',
  previousDay: 'Previous day',
  nextDay: 'Next day',
  previousWeek: 'Previous week',
  nextWeek: 'Next week',
  screenTime: 'Screen time',
  dailyAverage: 'Daily average',
  weekTotal: 'Total screen time',
  avg: 'avg',
  h: 'h',
  m: 'm',
  changeUp: (p) => `${p}% more than the week before`,
  changeDown: (p) => `${p}% less than the week before`,
  changeNone: 'same as the week before',
  updatedAt: (time) => `Updated today at ${time}`,
  categories: 'Categories',
  allCategories: 'All categories',
  mostUsed: 'Most used',
  all: 'All',
  apps: 'Apps',
  sites: 'Sites',
  site: 'Site',
  app: 'App',
  rest: 'Everything else',
  uncategorised: 'Uncategorised',
  changeCategory: 'Change category',
  byDefault: 'default',
  showAll: (n) => `Show all (${n})`,
  showLess: 'Show less',
  nothingYet: 'Nothing here yet',
  nothingYetHint: 'There is no active time in this period.',
  failed: 'The data could not be loaded.',
  demo: 'Demo data',
  demoNote: 'These numbers are made up. Your real tracking runs separately.',
  demoOff: 'Turn demo off',
  localNote: 'Your data stays on this computer',
  welcome: 'Tracking has started',
  welcomeText:
    'Screentime counts the time you spend in apps and on sites while you are at the computer. When you close the window, it stays in the tray next to the clock.',
  welcomeDemo: 'Look around with demo data',
  welcomeDone: 'Got it',
  general: 'General',
  language: 'Language',
  languageHint: 'Your own language. Translation tasks will use it too.',
  weekStart: 'First day of the week',
  auto: 'Auto',
  monday: 'Monday',
  sunday: 'Sunday',
  tracking: 'Tracking',
  idle: 'Treat me as away after',
  idleHint: 'Without mouse or keyboard. The whole pause is left out of the statistics.',
  video: 'Count watching videos',
  videoHint: 'Time keeps counting without input if a video or game is full screen or has sound.',
  system: 'System',
  autostart: 'Start with Windows',
  autostartHint: 'Opens in the tray, without a window.',
  reduceMotion: 'Reduce motion',
  reduceMotionHint: 'The Windows “Animation effects” setting is respected too.',
  demoHint: 'Five weeks of made-up statistics. Your real data is not changed.',
  privacy: 'Privacy',
  privacyText:
    'Everything is kept in a file on this computer. The app sends nothing to the internet. Only the site’s domain and the time per hour are saved: no page addresses, window titles or searches. Sites in private windows are counted too.',
  version: 'Version',
  category: {
    social: 'Social',
    entertainment: 'Entertainment',
    games: 'Games',
    productivity: 'Productivity',
    development: 'Development',
    creativity: 'Creativity',
    education: 'Education',
    reading: 'Reading & news',
    shopping: 'Shopping',
    other: 'Other',
  },
};

const STRINGS: Record<Language, Strings> = { ru, en };

export interface Locale {
  language: Language;
  t: Strings;
}

export const localeFor = (language: Language): Locale => ({ language, t: STRINGS[language] });

export const LocaleContext = createContext<Locale>(localeFor('ru'));
export const useLocale = () => useContext(LocaleContext);

export const categoryName = (t: Strings, category: Category | null) =>
  category ? t.category[category] : t.uncategorised;

/** `8h 23m`, `8 ч 23 мин`, `< 1m`. */
export function formatDuration(ms: number, t: Strings): string {
  const gap = t.h === 'h' ? '' : '\u00a0';
  const minutes = Math.floor(ms / 60_000);
  if (minutes === 0 && ms > 0) return `<\u00a01${gap}${t.m}`;
  const hours = Math.floor(minutes / 60);
  return hours > 0
    ? `${hours}${gap}${t.h} ${minutes % 60}${gap}${t.m}`
    : `${minutes}${gap}${t.m}`;
}
