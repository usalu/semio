/** ⌨️ Keyboard opening of an anchored panel: a tab pressed with Enter or Space moves the focus into the panel, Escape closes it and the focus returns to the tab. A pointer press moves nothing, so the drawing keeps its shortcuts.
 * @see https://www.w3.org/WAI/ARIA/apg/patterns/disclosure/
 */
import type { Anchor } from "../../../🔨️modules/⚓️panel-anchor/🟦️.ts";
import { ESCAPE_RANK_PANE_V1, registerEscapeSurfaceV1 } from "../../../🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
import { reactHostPort } from "../../🔌️Ports/⚛️react/🟦️.ts";

const requests = new WeakMap<Node, Set<Anchor>>();

const FOCUSABLE = 'input,textarea,select,button,a[href],[contenteditable="true"],[tabindex]';
const UNFOCUSABLE = ':disabled,[tabindex="-1"],[role="separator"],[type="hidden"]';
const TYPED = 'input:not([type="checkbox"]):not([type="radio"]):not([type="button"]):not([type="range"]),textarea';
const FRAMES = 30;

/** ⌨️ Notes that the tab under a click was pressed from the keyboard: the click counts no pointer press and the tab holds the focus. */
export function notePanelKeyboardOpenV1(event: { readonly detail: number; readonly target: EventTarget | null }, root: Node, anchor: Anchor): void {
  const tab = event.detail === 0 && event.target instanceof Element ? event.target.closest("[data-tab-id]") : null;
  if (tab === null || tab.ownerDocument.activeElement !== tab) return;
  requests.set(root, (requests.get(root) ?? new Set<Anchor>()).add(anchor));
}

/** 🎯️ The first control of the panel body a Tab would reach. */
function firstControl(body: HTMLElement | null): HTMLElement | undefined {
  return [...(body?.querySelectorAll<HTMLElement>(FOCUSABLE) ?? [])].find((element) => !element.matches(UNFOCUSABLE) && element.closest('[inert],[hidden],[aria-hidden="true"]') === null);
}

/** ⌨️ Serves a keyboard opening of the panel at `anchor`: once shown, its body takes the focus, else its open tab; while it holds the focus Escape closes it through `onClose`; once it closes, the focus it held returns to its tab. */
export function usePanelKeyboardOpenV1({ root, anchor, visible, tabId, panel, body, onClose }: {
  readonly root: HTMLElement | undefined;
  readonly anchor: Anchor;
  readonly visible: boolean;
  readonly tabId: string | undefined;
  readonly panel: { readonly current: HTMLElement | null };
  readonly body: { readonly current: HTMLElement | null };
  readonly onClose: (() => void) | undefined;
}): void {
  const latest = reactHostPort.useRef({ tabId, onClose });
  latest.current = { tabId, onClose };
  reactHostPort.useEffect(() => {
    if (!visible || typeof document === "undefined" || !requests.get(root ?? document)?.delete(anchor)) return;
    let frame = 0;
    let remaining = FRAMES;
    const focusInside = (): void => {
      const active = document.activeElement;
      if (active !== null && active !== document.body && active !== panel.current && active.closest('[data-slot="panel-chrome-tab-bar"]') === null) return;
      const target = firstControl(body.current) ?? (--remaining > 0 ? undefined : (panel.current?.querySelector<HTMLElement>(`[data-tab-id="${latest.current.tabId}"]`) ?? undefined));
      if (target) target.focus();
      else if (remaining > 0) frame = requestAnimationFrame(focusInside);
    };
    frame = requestAnimationFrame(focusInside);
    const release = registerEscapeSurfaceV1(ESCAPE_RANK_PANE_V1 - 0.5, (event) => {
      const target = event.target;
      if (!latest.current.onClose || !(target instanceof Element) || !panel.current?.contains(target)) return false;
      if (target.matches('select,[contenteditable="true"]') || (target.matches(TYPED) && (target as HTMLInputElement).value !== "")) return false;
      latest.current.onClose();
      return true;
    });
    return () => {
      cancelAnimationFrame(frame);
      release();
      const active = document.activeElement;
      if (active !== null && active !== document.body && !panel.current?.contains(active)) return;
      (root ?? document).querySelector<HTMLElement>(`[data-anchor="${anchor}"] [data-tab-id="${latest.current.tabId}"]`)?.focus();
    };
  }, [visible, anchor, root, panel, body]);
}
