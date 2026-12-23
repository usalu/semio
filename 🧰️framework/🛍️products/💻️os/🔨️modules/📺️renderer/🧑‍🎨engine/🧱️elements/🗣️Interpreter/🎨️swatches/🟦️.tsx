/** 🎨️ Colour swatches: a one-click colour choice and the recently used colours, persisted on this device only.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */
import { useSyncExternalStore } from "../../⚛️react-port/🟦️.ts";

export const RECENT_COLOR_CAPACITY = 8;
export const RECENT_COLOR_STORAGE_KEY = "semio.color.recent";

export function normalizeColor(value: string): string | null {
  const text = value.trim().toLowerCase();
  return /^#[0-9a-f]{6}([0-9a-f]{2})?$/.test(text) ? text.slice(0, 7) : null;
}

export function rememberColor(recent: readonly string[], value: string): readonly string[] {
  const color = normalizeColor(value);
  return color === null ? recent : [color, ...recent.filter((entry) => entry !== color)].slice(0, RECENT_COLOR_CAPACITY);
}

export function parseRecentColors(text: string | null): readonly string[] {
  try {
    const value: unknown = JSON.parse(text ?? "[]");
    return Array.isArray(value) ? value.reduceRight<readonly string[]>((recent, entry) => (typeof entry === "string" ? rememberColor(recent, entry) : recent), []) : [];
  } catch {
    return [];
  }
}

const listeners = new Set<() => void>();
let cached: { readonly text: string | null; readonly colors: readonly string[] } = { text: null, colors: [] };

const storage = (): Storage | null => {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
};

function recentColors(): readonly string[] {
  const text = storage()?.getItem(RECENT_COLOR_STORAGE_KEY) ?? null;
  if (text !== cached.text) cached = { text, colors: parseRecentColors(text) };
  return cached.colors;
}

export function recordRecentColor(value: string): void {
  const next = rememberColor(recentColors(), value);
  if (next === cached.colors) return;
  storage()?.setItem(RECENT_COLOR_STORAGE_KEY, JSON.stringify(next));
  for (const listener of listeners) listener();
}

const subscribe = (listener: () => void): (() => void) => {
  listeners.add(listener);
  globalThis.addEventListener?.("storage", listener);
  return () => {
    listeners.delete(listener);
    globalThis.removeEventListener?.("storage", listener);
  };
};

export function Swatch({ color, label, disabled, onPick }: { readonly color: string; readonly label: string; readonly disabled: boolean; readonly onPick: (color: string) => void }) {
  return <button type="button" data-slot="color-swatch" aria-label={`${label} ${color}`} title={`${label} ${color}`} disabled={disabled} className="size-5 shrink-0 cursor-pointer rounded-sm border border-border focus-visible:outline-2 focus-visible:outline-ring disabled:cursor-not-allowed disabled:opacity-50" style={{ backgroundColor: color }} onClick={() => onPick(color)} />;
}

export function RecentSwatches({ label, disabled, onPick }: { readonly label: string; readonly disabled: boolean; readonly onPick: (color: string) => void }) {
  const recent = useSyncExternalStore(subscribe, recentColors, recentColors);
  if (recent.length === 0) return null;
  return <span role="group" aria-label={label} className="flex w-full flex-wrap gap-1 pt-1">{recent.map((color) => <Swatch key={color} color={color} label={label} disabled={disabled} onPick={onPick} />)}</span>;
}
