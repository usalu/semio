import { shellOwnsInputV1 } from "../🐚️shell-input/🟦️.ts";
import table from "./🔣️.json";

/** ⌨️ One stop of the shell's Tab order: a chrome control, a window's own stop or a surface with Tab stops of its own. */
export type KeyboardStopV1 = `chrome:${string}` | `window:${string}` | `surface:${string}`;

export type KeyboardShellV1 = Readonly<{
  navbar: readonly string[];
  footer: readonly string[];
  anchors: readonly Readonly<{ anchor: number; tabs: readonly string[]; surface: string }>[];
  windows: readonly Readonly<{ id: string; chrome: readonly string[] }>[];
  hasTabStops: (surface: string) => boolean;
}>;

/** ⌨️ The shell's Tab order from the shared table, the twin of the native `keyboard_stop_order`; a window's surfaces are named `<window>:<part>`. @see [`🔣️.json`](./🔣️.json) */
export function keyboardStopOrderV1({ navbar, footer, anchors, windows, hasTabStops }: KeyboardShellV1): KeyboardStopV1[] {
  const controls = (names: readonly string[]): KeyboardStopV1[] => names.map((name): KeyboardStopV1 => `chrome:${name}`);
  const surfaces = (names: readonly string[]): KeyboardStopV1[] => names.filter(hasTabStops).map((name): KeyboardStopV1 => `surface:${name}`);
  return table.areas.flatMap((area): KeyboardStopV1[] => {
    if (area === "navbar") return controls(navbar);
    if (area === "footer") return controls(footer);
    if (area === "panels") return [...anchors].sort((a, b) => a.anchor - b.anchor).flatMap((panel) => [...controls(panel.tabs), ...surfaces([panel.surface])]);
    return windows.flatMap((window) => [...controls(window.chrome), ...table.windowStops.flatMap((part): KeyboardStopV1[] => (part === "frame" ? [`window:${window.id}`] : surfaces([`${window.id}:${part}`])))]);
  });
}

/** ⌨️ One key inside a surface of `stops` Tab stops: the focused index after it, `null` once focus has left. */
export function keyboardSurfaceStepV1(stops: number, focus: number | null, key: "tab" | "shift+tab" | "escape"): number | null {
  if (key === "escape") return null;
  const forward = key === "tab";
  const next = focus === null ? (forward ? 0 : stops - 1) : focus + (forward ? 1 : -1);
  return next >= 0 && next < stops ? next : null;
}

const CANVAS = '[role="application"],[data-dock-window-host]';

/** ⎋️ What one Escape steps back to from `target`: field → tree row → section header → panel tab → canvas. `null` on the canvas and outside every area, where Escape is the app's. */
export function keyboardBackTargetV1(target: Element, canvas: () => HTMLElement | null): HTMLElement | null {
  if (target.matches(CANVAS)) return null;
  const row = target.parentElement?.closest<HTMLElement>('[role="treeitem"]');
  if (row) return row;
  const header = target.closest('[data-slot="tree-section-wrapper"]')?.querySelector<HTMLElement>('[role="button"][aria-expanded]');
  if (header && !header.contains(target)) return header;
  const panel = target.closest('[data-slot="panel"]');
  if (panel === target) return null;
  if (panel) return (target.matches('[role="tab"]') ? null : panel.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')) ?? canvas();
  const host = target.closest<HTMLElement>("[data-dock-window-host]");
  return host ? (host.querySelector<HTMLElement>('[role="application"]') ?? host) : null;
}

/** ⎋️ Performs {@link keyboardBackTargetV1} inside `shell`, preferring the canvas that last had focus; `true` when focus moved. */
export function keyboardStepBackV1(shell: HTMLElement, target: EventTarget | null, lastCanvas: HTMLElement | null): boolean {
  if (!(target instanceof Element) || !shellOwnsInputV1(shell, target)) return false;
  const local = (element: HTMLElement) => shellOwnsInputV1(shell, element);
  const back = keyboardBackTargetV1(target, () => {
    if (lastCanvas?.isConnected && local(lastCanvas)) return lastCanvas;
    for (const selector of ['[data-dock-window-host] [role="application"]', "[data-dock-window-host]"]) {
      for (const candidate of shell.querySelectorAll<HTMLElement>(selector)) if (local(candidate)) return candidate;
    }
    return null;
  });
  if (!back || !local(back) || back === shell.ownerDocument.activeElement) return false;
  back.focus();
  return shell.ownerDocument.activeElement === back;
}
