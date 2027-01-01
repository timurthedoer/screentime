import { Check, ChevronDown } from 'lucide-react';
import { AnimatePresence, motion } from 'motion/react';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { categoryName, formatDuration, useLocale } from '../i18n';
import type { Entries, Entry } from '../model/stats';
import { CATEGORIES, type Category, type Item } from '../model/types';
import { CategoryIcon } from './CategoryIcon';
import { Segmented } from './controls';
import { ItemIcon } from './ItemIcon';

const COLLAPSED = 9;

interface Props {
  entries: Entries;
  /** `undefined` shows every category. */
  filter: Category | null | undefined;
  onSetCategory: (item: Item, category: Category | null) => void;
}

export function MostUsed({ entries, filter, onSetCategory }: Props) {
  const { t } = useLocale();
  const [kind, setKind] = useState<keyof Entries>('all');
  const [expanded, setExpanded] = useState(false);
  const [editing, setEditing] = useState<number | null>(null);

  const matching = entries[kind].filter(
    (entry) => filter === undefined || entry.item.category === filter,
  );
  const shown = expanded ? matching : matching.slice(0, COLLAPSED);
  const longest = matching[0]?.ms ?? 1;

  return (
    <section className="card most-used">
      <header className="card-header">
        <h2>{t.mostUsed}</h2>
        <Segmented
          label={t.mostUsed}
          value={kind}
          onChange={setKind}
          options={[
            { value: 'all', label: t.all },
            { value: 'apps', label: t.apps },
            { value: 'sites', label: t.sites },
          ]}
        />
      </header>

      {matching.length === 0 && (
        <p className="empty">
          <b>{t.nothingYet}</b>
          {t.nothingYetHint}
        </p>
      )}

      <ul className="entries">
        <AnimatePresence initial={false} mode="popLayout">
          {shown.map((entry, index) => (
            <motion.li
              key={`${entry.item.kind}:${entry.item.key}`}
              layout="position"
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, transition: { duration: 0.12 } }}
              transition={{
                type: 'spring',
                stiffness: 420,
                damping: 38,
                opacity: { duration: 0.2, delay: Math.min(index, 10) * 0.015 },
              }}
              style={{ zIndex: editing === entry.item.id ? 2 : undefined }}
            >
              <EntryRow
                entry={entry}
                share={entry.ms / longest}
                editing={editing === entry.item.id}
                onEdit={(open) => setEditing(open ? entry.item.id : null)}
                onSetCategory={(category) => {
                  setEditing(null);
                  onSetCategory(entry.item, category);
                }}
              />
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>

      {matching.length > COLLAPSED && (
        <button type="button" className="link show-all" onClick={() => setExpanded(!expanded)}>
          {expanded ? t.showLess : t.showAll(matching.length)}
          <ChevronDown size={15} data-open={expanded} aria-hidden />
        </button>
      )}
    </section>
  );
}

interface RowProps {
  entry: Entry;
  share: number;
  editing: boolean;
  onEdit: (open: boolean) => void;
  onSetCategory: (category: Category | null) => void;
}

function EntryRow({ entry, share, editing, onEdit, onSetCategory }: RowProps) {
  const { t } = useLocale();
  const { item, ms, slot } = entry;
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!editing) return;
    const close = (event: PointerEvent) => {
      if (!ref.current?.contains(event.target as Node)) onEdit(false);
    };
    const escape = (event: KeyboardEvent) => event.key === 'Escape' && onEdit(false);
    window.addEventListener('pointerdown', close);
    window.addEventListener('keydown', escape);
    return () => {
      window.removeEventListener('pointerdown', close);
      window.removeEventListener('keydown', escape);
    };
  }, [editing, onEdit]);

  return (
    <div className="entry" ref={ref}>
      <ItemIcon item={item} />
      <div className="entry-main">
        <div className="entry-line">
          <span className="entry-name" title={item.name}>
            {item.name}
          </span>
          <button
            type="button"
            className="category-chip"
            aria-haspopup="menu"
            aria-expanded={editing}
            title={t.changeCategory}
            onClick={() => onEdit(!editing)}
          >
            <span>{categoryName(t, item.category)}</span>
            <ChevronDown size={13} data-open={editing} aria-hidden />
          </button>
          <span className="entry-time">{formatDuration(ms, t)}</span>
        </div>
        <div className="entry-track">
          <div data-slot={slot} style={{ transform: `scaleX(${share})` }} />
        </div>
      </div>
      <AnimatePresence>
        {editing && <CategoryMenu item={item} onSelect={onSetCategory} />}
      </AnimatePresence>
    </div>
  );
}

function CategoryMenu(props: { item: Item; onSelect: (category: Category | null) => void }) {
  const { item, onSelect } = props;
  const { t } = useLocale();
  const ref = useRef<HTMLDivElement>(null);
  const [above, setAbove] = useState(false);

  useLayoutEffect(() => {
    const menu = ref.current!;
    const row = menu.parentElement!.getBoundingClientRect();
    setAbove(row.bottom + menu.offsetHeight > window.innerHeight && row.top > menu.offsetHeight);
    menu.querySelector<HTMLElement>('[aria-checked=true]')?.focus({ preventScroll: true });
  }, []);

  const move = (event: React.KeyboardEvent) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (!step) return;
    event.preventDefault();
    const buttons = [...ref.current!.querySelectorAll('button')];
    const index = buttons.indexOf(document.activeElement as HTMLButtonElement);
    buttons[(index + step + buttons.length) % buttons.length]!.focus();
  };

  return (
    <motion.div
      ref={ref}
      role="menu"
      aria-label={t.changeCategory}
      className="category-menu"
      data-above={above}
      initial={{ opacity: 0, scale: 0.95 }}
      animate={{ opacity: 1, scale: 1 }}
      exit={{ opacity: 0, scale: 0.97, transition: { duration: 0.1 } }}
      transition={{ type: 'spring', stiffness: 600, damping: 38 }}
      onKeyDown={move}
    >
      {[...CATEGORIES, null].map((category) => (
        <button
          key={category ?? 'none'}
          type="button"
          role="menuitemradio"
          aria-checked={category === item.category}
          onClick={() => onSelect(category)}
        >
          <CategoryIcon category={category} />
          <span>{categoryName(t, category)}</span>
          {category === item.defaultCategory && <small>{t.byDefault}</small>}
          {category === item.category && <Check size={15} aria-hidden />}
        </button>
      ))}
    </motion.div>
  );
}
