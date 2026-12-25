/** 🔎️ An app's declared find: reveal its panel tab, move the keyboard into its query field, and give the keyboard back to the canvas on Escape. */
import { type AppFindV1 } from "../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts";

const SURFACE = "[data-window-instance-id][tabindex=\"0\"]";
const FIELD = "data-ui-node-key";

/** 🗓️ Runs `work` after the next paint. */
export type AppFindSchedulerV1 = (work: () => void) => void;

const afterPaint: AppFindSchedulerV1 = (work) => void requestAnimationFrame(work);

/** 🎯️ Focuses the field keyed `fieldKey` under `root` and selects its text, waiting up to `attempts` paints for the revealed panel to mount it. */
export function focusAppFindFieldV1(root: ParentNode, fieldKey: string, schedule: AppFindSchedulerV1 = afterPaint, attempts = 60): void {
  const field = [...root.querySelectorAll<HTMLElement>(`[${FIELD}]`)].find((element) => element.getAttribute(FIELD) === fieldKey);
  if (field) {
    field.focus();
    if (field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) field.select();
    return;
  }
  if (attempts > 1) schedule(() => focusAppFindFieldV1(root, fieldKey, schedule, attempts - 1));
}

/** ⎋️ While installed, Escape in the query field returns the keyboard to the canvas that last held it, or else the first one; the field's own Escape law (dropping a draft) still runs first. Returns the uninstall. */
export function installAppFindEscapeV1(owner: Document, find: AppFindV1, later: AppFindSchedulerV1 = (work) => void setTimeout(work)): () => void {
  let surface: HTMLElement | null = null;
  const remember = (event: Event) => {
    const held = event.target instanceof Element ? event.target.closest<HTMLElement>(SURFACE) : null;
    if (held) surface = held;
  };
  const leave = (event: KeyboardEvent) => {
    if (event.key !== "Escape" || !(event.target instanceof Element) || event.target.getAttribute(FIELD) !== find.fieldKey) return;
    later(() => (surface?.isConnected ? surface : owner.querySelector<HTMLElement>(SURFACE))?.focus());
  };
  owner.addEventListener("focusin", remember, true);
  owner.addEventListener("keydown", leave, true);
  return () => {
    owner.removeEventListener("focusin", remember, true);
    owner.removeEventListener("keydown", leave, true);
  };
}
