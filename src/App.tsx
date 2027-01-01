import { ChartColumnStacked, FlaskConical, Hourglass, ShieldCheck, SlidersHorizontal } from 'lucide-react';
import { AnimatePresence, motion, MotionConfig, useReducedMotion } from 'motion/react';
import { useEffect, useMemo, useState } from 'react';
import { api } from './api';
import { Switch } from './components/controls';
import { LocaleContext, localeFor, useLocale } from './i18n';
import type { Settings, Status } from './model/types';
import { LimitsPage } from './pages/LimitsPage';
import { SettingsPage } from './pages/SettingsPage';
import { Statistics } from './pages/Statistics';
import { applyTheme } from './theme';

type Page = 'statistics' | 'limits' | 'settings';

const SPRING = { type: 'spring', stiffness: 460, damping: 38 } as const;

export function App() {
  const [status, setStatus] = useState<Status | null>(null);
  const systemReduced = useReducedMotion() ?? false;

  useEffect(() => {
    void api.getStatus().then(setStatus);
  }, []);

  const language = status?.settings.language ?? 'ru';
  const locale = useMemo(() => localeFor(language), [language]);
  const reduced = systemReduced || (status?.settings.reduceMotion ?? false);
  const theme = status?.settings.theme ?? 'system';

  useEffect(() => {
    document.documentElement.lang = language;
    document.documentElement.dataset.motion = reduced ? 'reduced' : 'full';
  }, [language, reduced]);

  useEffect(() => {
    applyTheme(theme);
    if (theme !== 'system') return;
    const media = window.matchMedia('(prefers-color-scheme: dark)');
    const onChange = () => applyTheme('system');
    media.addEventListener('change', onChange);
    return () => media.removeEventListener('change', onChange);
  }, [theme]);

  if (!status) return null;

  const change = (part: Partial<Settings>) => {
    const settings = { ...status.settings, ...part };
    setStatus({ ...status, settings });
    void api.saveSettings(settings);
  };
  const setDemo = async (demo: boolean) => {
    await api.setDemo(demo);
    setStatus({ ...status, demo });
  };
  const setAutostart = async (enabled: boolean) => {
    await api.setAutostart(enabled);
    setStatus(await api.getStatus());
  };

  return (
    <LocaleContext value={locale}>
      <MotionConfig reducedMotion={reduced ? 'always' : 'never'}>
        <Layout
          status={status}
          reduced={reduced}
          onChange={change}
          onDemo={(demo) => void setDemo(demo)}
          onAutostart={(enabled) => void setAutostart(enabled)}
          onStatus={setStatus}
        />
      </MotionConfig>
    </LocaleContext>
  );
}

interface LayoutProps {
  status: Status;
  reduced: boolean;
  onChange: (settings: Partial<Settings>) => void;
  onDemo: (enabled: boolean) => void;
  onAutostart: (enabled: boolean) => void;
  onStatus: (status: Status) => void;
}

function Layout({ status, reduced, onChange, onDemo, onAutostart, onStatus }: LayoutProps) {
  const { t } = useLocale();
  const [page, setPage] = useState<Page>('statistics');
  const pages = [
    { id: 'statistics' as const, label: t.statistics, Icon: ChartColumnStacked },
    { id: 'limits' as const, label: t.limits, Icon: Hourglass },
    { id: 'settings' as const, label: t.settings, Icon: SlidersHorizontal },
  ];

  return (
    <div className="layout">
      <aside className="sidebar">
        <nav>
          {pages.map(({ id, label, Icon }) => (
            <button
              key={id}
              type="button"
              aria-current={page === id ? 'page' : undefined}
              onClick={() => setPage(id)}
            >
              {page === id && (
                <motion.span className="nav-thumb" layoutId="nav" transition={SPRING} />
              )}
              <Icon size={18} aria-hidden />
              <span>{label}</span>
            </button>
          ))}
        </nav>
        <AnimatePresence mode="popLayout" initial={false}>
          {status.demo ? (
            <motion.div
              key="demo"
              className="demo-card"
              initial={{ opacity: 0, y: 12 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: 12 }}
              transition={SPRING}
            >
              <b>
                <FlaskConical size={15} aria-hidden /> {t.demo}
              </b>
              <p>{t.demoNote}</p>
              <button type="button" onClick={() => onDemo(false)}>
                {t.demoOff}
              </button>
            </motion.div>
          ) : (
            <motion.p
              key="local"
              className="local-note"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
            >
              <ShieldCheck size={15} aria-hidden />
              {t.localNote}
            </motion.p>
          )}
        </AnimatePresence>
      </aside>

      <main>
        <AnimatePresence mode="wait" initial={false}>
          <motion.div
            key={page}
            initial={{ opacity: 0, y: 8 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, transition: { duration: 0.08 } }}
            transition={{ duration: 0.22, ease: [0.2, 0.8, 0.2, 1] }}
          >
            {page === 'statistics' ? (
              <>
                <AnimatePresence initial={false}>
                  {!status.settings.welcomeDone && !status.demo && (
                    <Welcome
                      autostart={status.autostart}
                      onAutostart={onAutostart}
                      onDemo={() => onDemo(true)}
                      onDone={() => onChange({ welcomeDone: true })}
                    />
                  )}
                </AnimatePresence>
                <Statistics settings={status.settings} demo={status.demo} animated={!reduced} />
              </>
            ) : page === 'limits' ? (
              <LimitsPage status={status} onStatus={onStatus} />
            ) : (
              <SettingsPage
                status={status}
                onChange={onChange}
                onDemo={onDemo}
                onAutostart={onAutostart}
              />
            )}
          </motion.div>
        </AnimatePresence>
      </main>
    </div>
  );
}

interface WelcomeProps {
  autostart: boolean;
  onAutostart: (enabled: boolean) => void;
  onDemo: () => void;
  onDone: () => void;
}

function Welcome({ autostart, onAutostart, onDemo, onDone }: WelcomeProps) {
  const { t } = useLocale();
  return (
    <motion.section
      className="welcome-wrap"
      exit={{ height: 0, opacity: 0 }}
      transition={{ type: 'spring', stiffness: 300, damping: 34 }}
    >
      <div className="card welcome">
        <div>
          <h2>{t.welcome}</h2>
          <p>{t.welcomeText}</p>
        </div>
        <label>
          <Switch label={t.autostart} checked={autostart} onChange={onAutostart} />
          {t.autostart}
        </label>
        <div className="welcome-actions">
          <button type="button" className="primary" onClick={onDemo}>
            {t.welcomeDemo}
          </button>
          <button type="button" className="secondary" onClick={onDone}>
            {t.welcomeDone}
          </button>
        </div>
      </div>
    </motion.section>
  );
}
