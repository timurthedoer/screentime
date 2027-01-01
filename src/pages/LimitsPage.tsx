import { Hourglass } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { api } from '../api';
import { Segmented } from '../components/controls';
import { categoryName, formatDuration, useLocale } from '../i18n';
import { CATEGORIES, type Category, type Item, type LimitKind, type LimitStatus, type Status } from '../model/types';

interface Props {
  status: Status;
  onStatus: (status: Status) => void;
}

export function LimitsPage({ status, onStatus }: Props) {
  const { t } = useLocale();
  const [limits, setLimits] = useState<LimitStatus[]>([]);
  const [items, setItems] = useState<Item[]>([]);
  const [kind, setKind] = useState<LimitKind>('app');
  const [itemId, setItemId] = useState<number | ''>('');
  const [category, setCategory] = useState<Category | 'none'>('social');
  const [minutes, setMinutes] = useState(30);
  const [error, setError] = useState('');
  const [password, setPassword] = useState('');
  const [current, setCurrent] = useState('');
  const [next, setNext] = useState('');
  const [saved, setSaved] = useState(false);

  const reload = async () => {
    const [nextLimits, nextItems] = await Promise.all([api.listLimits(), api.listItems()]);
    setLimits(nextLimits);
    setItems(nextItems);
  };

  useEffect(() => {
    void reload();
    const timer = setInterval(() => void reload(), 5000);
    return () => clearInterval(timer);
  }, []);

  const choices = useMemo(
    () => items.filter((item) => item.kind === (kind === 'site' ? 'site' : 'app')),
    [items, kind],
  );

  const add = async () => {
    setError('');
    try {
      await api.saveLimit({
        id: 0,
        kind,
        itemId: kind === 'category' ? null : Number(itemId) || null,
        category: kind === 'category' && category !== 'none' ? category : null,
        uncategorised: kind === 'category' && category === 'none',
        minutes,
      });
      await reload();
    } catch (e) {
      setError(String(e));
    }
  };

  const remove = async (id: number) => {
    setError('');
    try {
      await api.deleteLimit(id, password || undefined);
      setPassword('');
      await reload();
    } catch {
      setError(status.hasPassword ? t.passwordWrong : t.needPassword);
    }
  };

  const savePassword = async () => {
    setError('');
    setSaved(false);
    try {
      await api.setPassword(next, current || undefined);
      setCurrent('');
      setNext('');
      setSaved(true);
      onStatus(await api.getStatus());
    } catch (e) {
      setError(String(e).includes('wrong') ? t.passwordWrong : String(e));
    }
  };

  const labelOf = (row: LimitStatus) => {
    if (row.limit.kind === 'category') {
      return categoryName(t, row.limit.uncategorised ? null : row.limit.category);
    }
    return row.name || t.limitItem;
  };

  return (
    <div className="page limits">
      <header className="page-header">
        <h1>{t.limits}</h1>
      </header>
      <p className="hint" style={{ margin: '0 18px 12px' }}>
        {t.limitsIntro}
      </p>

      <section>
        <h2 className="group-title">{t.limits}</h2>
        <div className="card group">
          {limits.length === 0 && <p className="hint" style={{ padding: '14px 0' }}>{t.nothingYet}</p>}
          {limits.map((row) => {
            const budget = row.limit.minutes * 60_000 + row.extraMs;
            return (
              <div className="limit-row" key={row.limit.id}>
                <div>
                  <b>
                    <Hourglass size={14} aria-hidden /> {labelOf(row)}
                  </b>
                  <div className="limit-meta">
                    {t.usedOf(formatDuration(row.usedMs, t), formatDuration(budget, t))}
                  </div>
                </div>
                <div className="limit-actions">
                  <button type="button" className="secondary" onClick={() => void remove(row.limit.id)}>
                    {t.removeLimit}
                  </button>
                </div>
              </div>
            );
          })}
          {status.hasPassword && (
            <div className="limit-form">
              <label>
                {t.needPassword}
                <input
                  className="password-field"
                  type="password"
                  autoComplete="off"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
              </label>
            </div>
          )}
        </div>
      </section>

      <section>
        <h2 className="group-title">{t.addLimit}</h2>
        <div className="card group">
          <div className="limit-form">
            <Segmented
              label={t.limitKind}
              value={kind}
              onChange={(value) => {
                setKind(value);
                setItemId('');
              }}
              options={[
                { value: 'app', label: t.limitApp },
                { value: 'site', label: t.limitSite },
                { value: 'category', label: t.limitCategory },
              ]}
            />
            {kind === 'category' ? (
              <label>
                {t.limitItem}
                <select value={category} onChange={(e) => setCategory(e.target.value as Category | 'none')}>
                  {CATEGORIES.map((id) => (
                    <option key={id} value={id}>
                      {categoryName(t, id)}
                    </option>
                  ))}
                  <option value="none">{t.uncategorised}</option>
                </select>
              </label>
            ) : (
              <label>
                {t.limitItem}
                <select
                  value={itemId}
                  onChange={(e) => setItemId(e.target.value ? Number(e.target.value) : '')}
                >
                  <option value="">{t.limitItem}</option>
                  {choices.map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.name}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {kind !== 'category' && choices.length === 0 && <p className="hint">{t.noItems}</p>}
            <label>
              {t.limitMinutes}
              <input
                type="number"
                min={1}
                max={1440}
                value={minutes}
                onChange={(e) => setMinutes(Number(e.target.value))}
              />
            </label>
            <button type="button" className="primary" onClick={() => void add()}>
              {t.saveLimit}
            </button>
          </div>
        </div>
      </section>

      <section>
        <h2 className="group-title">{t.password}</h2>
        <div className="card group">
          <div className="limit-form">
            <p className="hint">{t.passwordHint}</p>
            {status.hasPassword && (
              <label>
                {t.passwordCurrent}
                <input
                  type="password"
                  autoComplete="off"
                  value={current}
                  onChange={(e) => setCurrent(e.target.value)}
                />
              </label>
            )}
            <label>
              {t.passwordNew}
              <input
                type="password"
                autoComplete="new-password"
                value={next}
                onChange={(e) => setNext(e.target.value)}
              />
            </label>
            <button type="button" className="primary" onClick={() => void savePassword()}>
              {status.hasPassword ? t.passwordChange : t.passwordSet}
            </button>
            {saved && <p className="hint">{t.passwordSaved}</p>}
          </div>
        </div>
      </section>

      {error && <p className="error">{error}</p>}
    </div>
  );
}
