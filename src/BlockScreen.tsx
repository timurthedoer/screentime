import { Hourglass } from 'lucide-react';
import { useEffect, useState } from 'react';
import { api } from './api';
import { LocaleContext, localeFor, useLocale } from './i18n';
import type { BlockView } from './model/types';
import { applyTheme } from './theme';

export function BlockApp() {
  const [view, setView] = useState<BlockView | null>(null);

  useEffect(() => {
    let alive = true;
    const load = async () => {
      const next = await api.getBlock();
      if (!alive) return;
      setView(next);
      applyTheme(next.theme);
      document.documentElement.lang = next.language;
      document.documentElement.dataset.motion = next.reduceMotion ? 'reduced' : 'full';
    };
    void load();
    const timer = setInterval(() => void load(), 250);
    return () => {
      alive = false;
      clearInterval(timer);
    };
  }, []);

  if (!view) return null;
  return (
    <LocaleContext value={localeFor(view.language)}>
      <BlockScreen view={view} />
    </LocaleContext>
  );
}

function BlockScreen({ view }: { view: BlockView }) {
  const { t } = useLocale();
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const seconds = Math.ceil(view.waitRemainingMs / 1000);
  const clock = `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
  const name =
    view.kind === 'category'
      ? t.category[view.name as keyof typeof t.category] ?? t.uncategorised
      : view.name;

  const unlockWait = async () => {
    setError('');
    try {
      await api.unlockAfterWait();
    } catch (e) {
      setError(String(e));
    }
  };
  const unlockPassword = async () => {
    setError('');
    try {
      await api.unlockWithPassword(password);
      setPassword('');
    } catch {
      setError(t.passwordWrong);
    }
  };

  return (
    <div className="block-screen">
      <div className="block-card">
        <Hourglass size={42} aria-hidden />
        <h1>{t.blockTitle}</h1>
        <p>{t.blockReached(name || t.limits)}</p>
        <p>{t.blockWait}</p>
        <div className="block-wait">{view.waitReady ? '0:00' : clock}</div>
        <button type="button" className="primary" disabled={!view.waitReady} onClick={() => void unlockWait()}>
          {t.blockContinue}
        </button>
        {view.hasPassword ? (
          <>
            <p>{t.blockPassword}</p>
            <input
              className="password-field"
              type="password"
              autoComplete="off"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
            <button type="button" className="secondary" onClick={() => void unlockPassword()}>
              {t.blockUnlock}
            </button>
          </>
        ) : (
          <p>{t.blockNoPassword}</p>
        )}
        {error && <p className="error">{error}</p>}
      </div>
    </div>
  );
}
