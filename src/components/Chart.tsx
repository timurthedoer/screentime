import { AnimatePresence, motion } from 'motion/react';
import { useEffect, useState, type CSSProperties, type ReactNode } from 'react';
import { formatDuration, useLocale } from '../i18n';
import { stackTotal, type Stack } from '../model/stats';

export interface Column {
  stack: Stack;
  label: string;
  /** Heading of the hover card. */
  title: string;
  dimmed?: boolean;
  current?: boolean;
  disabled?: boolean;
}

interface Props {
  kind: 'days' | 'hours';
  columns: Column[];
  max: number;
  ticks: { at: number; label: string }[];
  average?: number;
  /** Names of the three leading categories and of the grey rest. */
  names: string[];
  summary: string;
  onPick?: (index: number) => void;
}

/** Labels closer than this share of the height would touch. */
const LABEL_GAP = 0.18;

export function Chart(props: Props) {
  const { kind, columns, max, ticks, average, names, summary, onPick } = props;
  const { t } = useLocale();
  const [hovered, setHovered] = useState<number | null>(null);
  const grown = useGrown();

  const count = columns.length;
  const cell = 100 / count;
  const averageAt = average === undefined ? null : Math.min(1, average / max);
  const showAverage = averageAt !== null && averageAt > 0;
  const hoveredColumn = hovered === null ? undefined : columns[hovered];

  return (
    <div className={`chart chart-${kind}`} data-grown={grown} role="group" aria-label={summary}>
      <div className="plot" onPointerLeave={() => setHovered(null)}>
        <Grid verticals={kind === 'days' ? 7 : 4} />

        <div className="bars" style={{ '--count': count } as CSSProperties}>
          {columns.map((column, index) => (
            <Bar
              key={index}
              index={index}
              stack={column.stack}
              max={max}
              grown={grown}
              dimmed={column.dimmed ?? false}
              faded={hovered !== null && hovered !== index}
            />
          ))}
        </div>

        {averageAt !== null && (
          <div
            className="average"
            style={{
              transform: `translateY(${-(grown ? averageAt : 0) * 100}%)`,
              opacity: showAverage ? 1 : 0,
            }}
          >
            <svg aria-hidden>
              <line x1="0" y1="50%" x2="100%" y2="50%" />
            </svg>
            <span>{t.avg}</span>
          </div>
        )}

        {ticks.map((tick) => (
          <span
            key={tick.at}
            className="tick"
            style={{
              bottom: `${tick.at * 100}%`,
              opacity: showAverage && Math.abs(tick.at - averageAt) < LABEL_GAP ? 0 : 1,
            }}
          >
            {tick.label}
          </span>
        ))}

        {columns.map((column, index) => {
          const position = { left: `${index * cell}%`, width: `${cell}%` };
          const label = column.label && (
            <span className="column-label" data-current={column.current}>
              {column.label}
            </span>
          );
          const hover = {
            onPointerEnter: () => setHovered(column.disabled ? null : index),
            onFocus: () => setHovered(index),
            onBlur: () => setHovered(null),
          };
          return onPick ? (
            <button
              key={index}
              type="button"
              className="column"
              style={position}
              disabled={column.disabled}
              aria-label={`${column.title}, ${formatDuration(stackTotal(column.stack), t)}`}
              aria-current={column.current ? 'date' : undefined}
              onClick={() => onPick(index)}
              {...hover}
            >
              {label}
            </button>
          ) : (
            <div key={index} className="column" style={position} {...hover}>
              {label}
            </div>
          );
        })}

        <AnimatePresence>
          {hovered !== null && hoveredColumn && (
            <motion.div
              key="hover-card"
              className="hover-card"
              initial={{ opacity: 0, scale: 0.94, left: `${(hovered + 0.5) * cell}%` }}
              animate={{ opacity: 1, scale: 1, left: `${(hovered + 0.5) * cell}%` }}
              exit={{ opacity: 0, scale: 0.96, transition: { duration: 0.12 } }}
              transition={{ type: 'spring', stiffness: 520, damping: 38 }}
            >
              <HoverCard column={hoveredColumn} names={names} />
            </motion.div>
          )}
        </AnimatePresence>
      </div>
    </div>
  );
}

function HoverCard({ column, names }: { column: Column; names: string[] }): ReactNode {
  const { t } = useLocale();
  return (
    <>
      <div className="hover-title">
        <span>{column.title}</span>
        <b>{formatDuration(stackTotal(column.stack), t)}</b>
      </div>
      {column.stack.map((ms, slot) =>
        ms > 0 ? (
          <div key={slot} className="hover-row">
            <i data-slot={slot} />
            <span>{names[slot]}</span>
            <span>{formatDuration(ms, t)}</span>
          </div>
        ) : null,
      )}
    </>
  );
}

interface BarProps {
  index: number;
  stack: Stack;
  max: number;
  grown: boolean;
  dimmed: boolean;
  faded: boolean;
}

/**
 * Every colour is a full-height layer that slides up to the running total, the
 * biggest at the back. Only `transform` and `clip-path` change, so CSS can
 * retarget a running animation smoothly and without layout.
 */
function Bar({ index, stack, max, grown, dimmed, faded }: BarProps) {
  const level = (ms: number) => (grown ? Math.min(1, ms / max) : 0);
  const top = level(stackTotal(stack));
  const tops = [
    top,
    level(stack[0] + stack[1] + stack[2]),
    level(stack[0] + stack[1]),
    level(stack[0]),
  ];
  return (
    <div
      className="bar"
      data-dimmed={dimmed}
      data-faded={faded}
      style={
        {
          '--i': index,
          clipPath: `inset(${(1 - top) * 100}% 0 0 0 round var(--bar-radius) var(--bar-radius) 0 0)`,
        } as CSSProperties
      }
    >
      {tops.map((value, layer) => (
        <div
          key={layer}
          className="layer"
          data-slot={3 - layer}
          style={{ transform: `translateY(${(1 - value) * 100}%)` }}
        />
      ))}
    </div>
  );
}

function Grid({ verticals }: { verticals: number }) {
  return (
    <svg className="grid" aria-hidden>
      {[0, 25, 50, 75, 100].map((y) => (
        <line key={y} x1="0" x2="100%" y1={`${y}%`} y2={`${y}%`} />
      ))}
      {Array.from({ length: verticals + 1 }, (_, i) => {
        const x = `${(i / verticals) * 100}%`;
        return <line key={`v${i}`} className="vertical" x1={x} x2={x} y1="0" y2="100%" />;
      })}
    </svg>
  );
}

/** False for the first painted frame, so that the bars grow from zero. */
function useGrown() {
  const [grown, setGrown] = useState(false);
  useEffect(() => {
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => setGrown(true));
    });
    return () => cancelAnimationFrame(frame);
  }, []);
  return grown;
}
