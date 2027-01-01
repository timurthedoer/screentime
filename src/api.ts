import { invoke, isTauri } from '@tauri-apps/api/core';
import { REFERENCE_TODAY, referenceWeek } from './dev/referenceWeek';
import type { Day } from './model/dates';
import type {
  BlockView,
  Category,
  Item,
  Limit,
  LimitStatus,
  Settings,
  Status,
  WeekData,
} from './model/types';

export interface Api {
  getStatus(): Promise<Status>;
  getWeek(start: Day): Promise<WeekData>;
  getIcon(id: number): Promise<string | null>;
  setCategory(id: number, category: Category | null): Promise<void>;
  saveSettings(settings: Settings): Promise<void>;
  setDemo(enabled: boolean): Promise<void>;
  setAutostart(enabled: boolean): Promise<void>;
  listItems(): Promise<Item[]>;
  listLimits(): Promise<LimitStatus[]>;
  saveLimit(limit: Limit, password?: string): Promise<Limit>;
  deleteLimit(id: number, password?: string): Promise<void>;
  setPassword(next: string, current?: string): Promise<void>;
  getBlock(): Promise<BlockView>;
  unlockWithPassword(password: string): Promise<void>;
  unlockAfterWait(): Promise<void>;
}

const native: Api = {
  getStatus: () => invoke('get_status'),
  getWeek: (start) => invoke('get_week', { start }),
  getIcon: (id) => invoke('get_icon', { id }),
  setCategory: (id, category) => invoke('set_category', { id, category }),
  saveSettings: (settings) => invoke('save_settings', { settings }),
  setDemo: (enabled) => invoke('set_demo', { enabled }),
  setAutostart: (enabled) => invoke('set_autostart', { enabled }),
  listItems: () => invoke('list_items'),
  listLimits: () => invoke('list_limits'),
  saveLimit: (limit, password) => invoke('save_limit', { limit, password: password ?? null }),
  deleteLimit: (id, password) => invoke('delete_limit', { id, password: password ?? null }),
  setPassword: (next, current) => invoke('set_password', { next, current: current ?? null }),
  getBlock: () => invoke('get_block'),
  unlockWithPassword: (password) => invoke('unlock_with_password', { password }),
  unlockAfterWait: () => invoke('unlock_after_wait'),
};

const previewSettings: Settings = {
  language: 'en',
  weekStart: 'auto',
  idleMinutes: 2,
  countVideo: true,
  reduceMotion: false,
  welcomeDone: true,
  trayHintShown: true,
  theme: 'system',
};

/** Shows the design reference when the UI runs in a plain browser. */
const preview: Api = {
  getStatus: async () => ({
    settings: previewSettings,
    demo: false,
    autostart: false,
    version: 'preview',
    hasPassword: false,
  }),
  getWeek: async (start) =>
    start === REFERENCE_TODAY ? referenceWeek : { ...referenceWeek, start, rows: [] },
  getIcon: async () => null,
  setCategory: async () => {},
  saveSettings: async (settings) => {
    previewSettings.theme = settings.theme;
    previewSettings.language = settings.language;
  },
  setDemo: async () => {},
  setAutostart: async () => {},
  listItems: async () => [],
  listLimits: async () => [],
  saveLimit: async (limit) => limit,
  deleteLimit: async () => {},
  setPassword: async () => {},
  getBlock: async () => ({
    active: false,
    limitId: 0,
    name: '',
    kind: '',
    waitRemainingMs: 0,
    waitReady: false,
    extraMinutes: 1,
    hasPassword: false,
    language: 'ru',
    theme: 'system',
    reduceMotion: false,
  }),
  unlockWithPassword: async () => {},
  unlockAfterWait: async () => {},
};

export const isPreview = import.meta.env.DEV && !isTauri();
export const api: Api = isPreview ? preview : native;
