import { AnimatePresence, motion } from 'motion/react';
import { categoryName, formatDuration, useLocale } from '../i18n';
import type { CategoryTotal } from '../model/stats';
import type { Category } from '../model/types';
import { CategoryIcon } from './CategoryIcon';

interface Props {
  categories: CategoryTotal[];
  total: number;
  /** `undefined` means no filter. */
  selected: Category | null | undefined;
  onSelect: (category: Category | null | undefined) => void;
}

export function Categories({ categories, total, selected, onSelect }: Props) {
  const { t } = useLocale();
  return (
    <section className="card">
      <header className="card-header">
        <h2>{t.categories}</h2>
        <AnimatePresence>
          {selected !== undefined && (
            <motion.button
              type="button"
              className="link"
              initial={{ opacity: 0, x: 6 }}
              animate={{ opacity: 1, x: 0 }}
              exit={{ opacity: 0, x: 6 }}
              onClick={() => onSelect(undefined)}
            >
              {t.allCategories}
            </motion.button>
          )}
        </AnimatePresence>
      </header>
      <ul className="categories">
        <AnimatePresence initial={false} mode="popLayout">
          {categories.map(({ id, ms, slot }) => (
            <motion.li
              key={id ?? 'none'}
              layout="position"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0, transition: { duration: 0.1 } }}
              transition={{ type: 'spring', stiffness: 420, damping: 38 }}
            >
              <button
                type="button"
                aria-pressed={selected === id}
                data-muted={selected !== undefined && selected !== id}
                onClick={() => onSelect(selected === id ? undefined : id)}
              >
                <i data-slot={slot}>
                  <CategoryIcon category={id} />
                </i>
                <span>{categoryName(t, id)}</span>
                <small>{total > 0 ? Math.round((ms / total) * 100) : 0}%</small>
                <span className="category-time">{formatDuration(ms, t)}</span>
              </button>
            </motion.li>
          ))}
        </AnimatePresence>
      </ul>
    </section>
  );
}
