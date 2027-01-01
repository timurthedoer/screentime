import NumberFlow, { NumberFlowGroup } from '@number-flow/react';
import { motion } from 'motion/react';
import { useId, type ReactNode } from 'react';
import { useLocale } from '../i18n';

const SPRING = { type: 'spring', stiffness: 520, damping: 40 } as const;

interface SegmentedProps<T extends string> {
  value: T;
  options: { value: T; label: string }[];
  onChange: (value: T) => void;
  label: string;
}

export function Segmented<T extends string>(props: SegmentedProps<T>) {
  const { value, options, onChange, label } = props;
  const id = useId();
  return (
    <div className="segmented" role="radiogroup" aria-label={label}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          role="radio"
          aria-checked={option.value === value}
          onClick={() => onChange(option.value)}
        >
          {option.value === value && (
            <motion.span className="segmented-thumb" layoutId={id} transition={SPRING} />
          )}
          <span>{option.label}</span>
        </button>
      ))}
    </div>
  );
}

interface SwitchProps {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label: string;
}

export function Switch({ checked, onChange, label }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      className="switch"
      aria-checked={checked}
      aria-label={label}
      onClick={() => onChange(!checked)}
    >
      <motion.span layout transition={SPRING} />
    </button>
  );
}

/** Hours and minutes whose digits roll to the new value. */
export function Duration({ ms, animated }: { ms: number; animated: boolean }): ReactNode {
  const { t, language } = useLocale();
  const minutes = Math.floor(ms / 60_000);
  const hours = Math.floor(minutes / 60);
  const unit = (text: string) => (language === 'ru' ? `\u00a0${text}` : text);
  return (
    <span className="duration">
      <NumberFlowGroup>
        {hours > 0 && <NumberFlow value={hours} suffix={unit(t.h)} animated={animated} />}
        <NumberFlow value={minutes % 60} suffix={unit(t.m)} animated={animated} />
      </NumberFlowGroup>
    </span>
  );
}
