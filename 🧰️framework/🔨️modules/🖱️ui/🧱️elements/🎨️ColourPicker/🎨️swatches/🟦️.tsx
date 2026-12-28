/** 🎨️ One device-local colour history for every editor and picker. */
import { useSyncExternalStore } from "react";
import { SharedBorderRow } from "../../🪢️SharedBorderRow/🟦️.tsx";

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

function recentColors(): readonly string[] {
  try {
    const text = globalThis.localStorage?.getItem(RECENT_COLOR_STORAGE_KEY) ?? null;
    if (text !== cached.text) cached = { text, colors: parseRecentColors(text) };
  } catch {
    return cached.colors;
  }
  return cached.colors;
}

export function recordRecentColor(value: string): void {
  const next = rememberColor(recentColors(), value);
  if (next === cached.colors || next[0] === cached.colors[0]) return;
  const text = JSON.stringify(next);
  try {
    globalThis.localStorage?.setItem(RECENT_COLOR_STORAGE_KEY, text);
    cached = { text: globalThis.localStorage ? text : null, colors: next };
  } catch {
    cached = { text: cached.text, colors: next };
  }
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
  return <button type="button" data-slot="color-swatch" data-shared-border-cell="" aria-label={`${label} ${color}`} title={`${label} ${color}`} disabled={disabled} className="min-h-6 min-w-6 grow basis-1/8 cursor-pointer pointer-coarse:min-h-11 pointer-coarse:min-w-11 pointer-coarse:basis-1/4 [forced-color-adjust:none] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring disabled:cursor-not-allowed disabled:opacity-50" style={{ backgroundColor: color }} onClick={() => onPick(color)} />;
}

export function RecentSwatches({ label, disabled, onPick }: { readonly label: string; readonly disabled: boolean; readonly onPick: (color: string) => void }) {
  const recent = useSyncExternalStore(subscribe, recentColors, recentColors);
  if (recent.length === 0) return null;
  return <SharedBorderRow as="span" wrap role="group" aria-label={label} className="w-full">{recent.map((color) => <Swatch key={color} color={color} label={label} disabled={disabled} onPick={onPick} />)}</SharedBorderRow>;
}
