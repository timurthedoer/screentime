import { useEffect, useState } from 'react';
import { api } from '../api';
import { brandFor } from '../brands';
import type { Item } from '../model/types';

/** Keyed by item key, because demo and real data number their items alike. */
const icons = new Map<string, Promise<string | null>>();

function loadIcon(item: Item) {
  let icon = icons.get(item.key);
  if (!icon) {
    icon = api.getIcon(item.id).catch(() => null);
    icons.set(item.key, icon);
  }
  return icon;
}

export function ItemIcon({ item }: { item: Item }) {
  const [source, setSource] = useState<string | null>(null);
  useEffect(() => {
    if (!item.hasIcon) return;
    let active = true;
    void loadIcon(item).then((url) => active && setSource(url));
    return () => {
      active = false;
    };
  }, [item.key, item.hasIcon]);

  if (item.hasIcon) {
    return <span className="item-icon">{source && <img src={source} alt="" />}</span>;
  }
  const brand = brandFor(item);
  return (
    <span
      className="item-icon item-icon-tile"
      style={{ background: brand.background, color: brand.foreground }}
      aria-hidden
    >
      {brand.path ? (
        <svg viewBox="0 0 24 24">
          <path d={brand.path} fill="currentColor" />
        </svg>
      ) : (
        item.name.charAt(0).toUpperCase()
      )}
    </span>
  );
}
