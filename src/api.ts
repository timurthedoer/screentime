import { invoke, isTauri } from '@tauri-apps/api/core';
import { REFERENCE_TODAY, referenceWeek } from './dev/referenceWeek';
import type { Day } from './model/dates';
import type { Category, Settings, Status, WeekData } from './model/types';

export interface Api {
  getStatus(): Promise<Status>;
  getWeek(start: Day): Promise<WeekData>;
  getIcon(id: number): Promise<string | null>;
  setCategory(id: number, category: Category | null): Promise<void>;
  saveSettings(settings: Settings): Promise<void>;
  setDemo(enabled: boolean): Promise<void>;
  setAutostart(enabled: boolean): Promise<void>;
}

const native: Api = {
  getStatus: () => invoke('get_status'),
  getWeek: (start) => invoke('get_week', { start }),
  getIcon: (id) => invoke('get_icon', { id }),
  setCategory: (id, category) => invoke('set_category', { id, category }),
  saveSettings: (settings) => invoke('save_settings', { settings }),
  setDemo: (enabled) => invoke('set_demo', { enabled }),
  setAutostart: (enabled) => invoke('set_autostart', { enabled }),
};

/** Shows the design reference when the UI runs in a plain browser. */
const preview: Api = {
  getStatus: async () => ({
    settings: {
      language: 'en',
      weekStart: 'auto',
      idleMinutes: 2,
      countVideo: true,
      reduceMotion: false,
      welcomeDone: true,
      trayHintShown: true,
    },
    demo: false,
    autostart: false,
    version: 'preview',
  }),
  getWeek: async (start) =>
    start === REFERENCE_TODAY ? referenceWeek : { ...referenceWeek, start, rows: [] },
  getIcon: async () => null,
  setCategory: async () => {},
  saveSettings: async () => {},
  setDemo: async () => {},
  setAutostart: async () => {},
};

export const isPreview = import.meta.env.DEV && !isTauri();
export const api: Api = isPreview ? preview : native;
