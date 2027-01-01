import type { ReactNode } from 'react';
import { Segmented, Switch } from '../components/controls';
import { useLocale } from '../i18n';
import type { Language, Settings, Status, Theme } from '../model/types';

interface Props {
  status: Status;
  onChange: (settings: Partial<Settings>) => void;
  onDemo: (enabled: boolean) => void;
  onAutostart: (enabled: boolean) => void;
}

const IDLE_MINUTES = ['1', '2', '5', '10'];

export function SettingsPage({ status, onChange, onDemo, onAutostart }: Props) {
  const { t } = useLocale();
  const { settings } = status;
  return (
    <div className="page settings">
      <header className="page-header">
        <h1>{t.settings}</h1>
      </header>

      <Group title={t.general}>
        <Setting title={t.language} hint={t.languageHint}>
          <Segmented<Language>
            label={t.language}
            value={settings.language}
            onChange={(language) => onChange({ language })}
            options={[
              { value: 'ru', label: 'Русский' },
              { value: 'en', label: 'English' },
            ]}
          />
        </Setting>
        <Setting title={t.theme} hint={t.themeHint}>
          <Segmented<Theme>
            label={t.theme}
            value={settings.theme}
            onChange={(theme) => onChange({ theme })}
            options={[
              { value: 'system', label: t.themeSystem },
              { value: 'light', label: t.themeLight },
              { value: 'dark', label: t.themeDark },
            ]}
          />
        </Setting>
        <Setting title={t.weekStart}>
          <Segmented
            label={t.weekStart}
            value={settings.weekStart}
            onChange={(weekStart) => onChange({ weekStart })}
            options={[
              { value: 'auto', label: t.auto },
              { value: 'monday', label: t.monday },
              { value: 'sunday', label: t.sunday },
            ]}
          />
        </Setting>
      </Group>

      <Group title={t.tracking}>
        <Setting title={t.idle} hint={t.idleHint}>
          <Segmented
            label={t.idle}
            value={String(settings.idleMinutes)}
            onChange={(minutes) => onChange({ idleMinutes: Number(minutes) })}
            options={IDLE_MINUTES.map((m) => ({ value: m, label: `${m} ${t.m}` }))}
          />
        </Setting>
        <Setting title={t.video} hint={t.videoHint}>
          <Switch
            label={t.video}
            checked={settings.countVideo}
            onChange={(countVideo) => onChange({ countVideo })}
          />
        </Setting>
      </Group>

      <Group title={t.system}>
        <Setting title={t.autostart} hint={t.autostartHint}>
          <Switch label={t.autostart} checked={status.autostart} onChange={onAutostart} />
        </Setting>
        <Setting title={t.reduceMotion} hint={t.reduceMotionHint}>
          <Switch
            label={t.reduceMotion}
            checked={settings.reduceMotion}
            onChange={(reduceMotion) => onChange({ reduceMotion })}
          />
        </Setting>
        <Setting title={t.demo} hint={t.demoHint}>
          <Switch label={t.demo} checked={status.demo} onChange={onDemo} />
        </Setting>
      </Group>

      <Group title={t.privacy}>
        <p className="privacy">{t.privacyText}</p>
      </Group>

      <p className="version">
        Screentime · {t.version} {status.version}
      </p>
    </div>
  );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section>
      <h2 className="group-title">{title}</h2>
      <div className="card group">{children}</div>
    </section>
  );
}

function Setting(props: { title: string; hint?: string; children: ReactNode }) {
  return (
    <div className="setting">
      <div>
        <p>{props.title}</p>
        {props.hint && <small>{props.hint}</small>}
      </div>
      {props.children}
    </div>
  );
}
