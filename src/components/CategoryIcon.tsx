import {
  BookOpen,
  Brush,
  CircleHelp,
  Clapperboard,
  Code2,
  Gamepad2,
  GraduationCap,
  Layers,
  ListChecks,
  MessageCircle,
  ShoppingBag,
  type LucideIcon,
} from 'lucide-react';
import type { Category } from '../model/types';

const ICONS: Record<Category, LucideIcon> = {
  social: MessageCircle,
  entertainment: Clapperboard,
  games: Gamepad2,
  productivity: ListChecks,
  development: Code2,
  creativity: Brush,
  education: GraduationCap,
  reading: BookOpen,
  shopping: ShoppingBag,
  other: Layers,
};

export function CategoryIcon({ category }: { category: Category | null }) {
  const Icon = category ? ICONS[category] : CircleHelp;
  return <Icon size={16} strokeWidth={2} aria-hidden />;
}
