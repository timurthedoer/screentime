import { useCallback, useEffect, useRef, useState } from 'react';
import { api, isPreview } from './api';
import { REFERENCE_TODAY } from './dev/referenceWeek';
import { daysBetween, today, type Day } from './model/dates';
import type { WeekData } from './model/types';

/** The tracker saves every five seconds, so asking more often is pointless. */
const REFRESH_MS = 5000;

export const currentDay = (): Day => (isPreview ? REFERENCE_TODAY : today());

/**
 * Loads a week and keeps it fresh while it contains today. The previous week
 * stays on screen until the next one arrives, so the chart morphs between them
 * instead of blinking.
 */
export function useWeek(start: Day, demo: boolean) {
  const [now, setNow] = useState(currentDay);
  const [week, setWeek] = useState<WeekData | null>(null);
  const [updatedAt, setUpdatedAt] = useState<Date | null>(null);
  const [failed, setFailed] = useState(false);
  const latest = useRef(0);

  const reload = useCallback(async () => {
    const request = ++latest.current;
    try {
      const data = await api.getWeek(start);
      if (request !== latest.current) return;
      setWeek(data);
      setUpdatedAt(new Date());
      setFailed(false);
    } catch {
      if (request === latest.current) setFailed(true);
    }
  }, [start]);

  useEffect(() => {
    void reload();
  }, [reload, demo]);

  useEffect(() => {
    const timer = setInterval(() => {
      const day = currentDay();
      setNow(day);
      const age = daysBetween(start, day);
      if (!document.hidden && age >= 0 && age < 7) void reload();
    }, REFRESH_MS);
    return () => clearInterval(timer);
  }, [reload, start]);

  return { week, today: now, updatedAt, failed, reload };
}
