import { treeOwns } from "../ownership.ts";

/** 🌳️ One visible tree row as the keyboard pattern sees it. */
export type TreeNavRowV1 = Readonly<{ level: number; expanded: boolean | undefined }>;

/** ⌨️ What a key does in the WAI-ARIA tree pattern: move focus to a row, or activate (click) a row to fold, unfold or open it. */
export type TreeNavIntentV1 = Readonly<{ kind: "focus"; index: number }> | Readonly<{ kind: "click"; index: number }>;

export function treeNavigateV1(key: string, rows: readonly TreeNavRowV1[], current: number): TreeNavIntentV1 | null {
  if (rows.length === 0 || current < 0 || current >= rows.length) return null;
  const row = rows[current]!;
  switch (key) {
    case "ArrowDown": return current + 1 < rows.length ? { kind: "focus", index: current + 1 } : null;
    case "ArrowUp": return current > 0 ? { kind: "focus", index: current - 1 } : null;
    case "Home": return { kind: "focus", index: 0 };
    case "End": return { kind: "focus", index: rows.length - 1 };
    case "ArrowRight":
      if (row.expanded === false) return { kind: "click", index: current };
      if (row.expanded === true && current + 1 < rows.length && rows[current + 1]!.level > row.level) return { kind: "focus", index: current + 1 };
      return null;
    case "ArrowLeft": {
      if (row.expanded === true) return { kind: "click", index: current };
      for (let index = current - 1; index >= 0; index--) if (rows[index]!.level < row.level) return { kind: "focus", index };
      return null;
    }
    case "Enter":
    case " ": return { kind: "click", index: current };
    default: return null;
  }
}

const ROW_SELECTOR = '[role="treeitem"]';

/** 🌳️ Visible rows of a tree root in document order: rows inside hidden or inert subtrees are skipped. */
export function visibleTreeRowsV1(root: Element): HTMLElement[] {
  return [...root.querySelectorAll<HTMLElement>(ROW_SELECTOR)].filter((row) => treeOwns(root, row) && row.closest('[hidden],[inert],[aria-hidden="true"]') === null);
}

function rowOf(element: HTMLElement): TreeNavRowV1 {
  const expanded = element.getAttribute("aria-expanded");
  return { level: Number(element.getAttribute("aria-level") ?? "1") || 1, expanded: expanded === null ? undefined : expanded === "true" };
}

/** 🌳️ Applies the roving tabindex: the active row is the one tab stop (`0`), every other row is `-1`. */
export function applyRovingTabindexV1(root: Element, active: HTMLElement | null): HTMLElement | null {
  const rows = visibleTreeRowsV1(root);
  const stop = active !== null && rows.includes(active) ? active : (rows.find((row) => row.getAttribute("aria-selected") === "true") ?? rows[0] ?? null);
  for (const row of rows) {
    const wanted = row === stop ? "0" : "-1";
    if (row.getAttribute("tabindex") !== wanted) row.setAttribute("tabindex", wanted);
  }
  return stop;
}

/** 🪟️ Asks the host to mount a window row that is not in the DOM yet: the owning window element and the 1-based logical position. Returns whether the request was accepted. */
export type TreeWindowSeekV1 = (owner: HTMLElement, position: number) => boolean;

type WindowRequestV1 = Readonly<{ owner: HTMLElement; position: number }>;

const WINDOW_SELECTOR = "[data-tree-window-path]";

function windowNumber(element: Element, name: string): number {
  return Number(element.getAttribute(name) ?? "");
}

function windowRowRequest(root: Element, rows: readonly HTMLElement[], current: number, key: string): WindowRequestV1 | undefined {
  const ascending = root.getAttribute("data-tree-direction") !== "up";
  const edge = (index: number): { owner: HTMLElement; offset: number; length: number; total: number; position: number } | undefined => {
    const candidate = rows[index];
    const owner = candidate?.hasAttribute("data-tree-window-row") ? candidate.closest<HTMLElement>(WINDOW_SELECTOR) : null;
    if (!candidate || !owner) return undefined;
    const position = windowNumber(candidate, "aria-posinset");
    const total = windowNumber(candidate, "aria-setsize");
    return Number.isInteger(position) && Number.isInteger(total) ? { owner, offset: windowNumber(owner, "data-tree-window-offset"), length: windowNumber(owner, "data-tree-window-length"), total, position } : undefined;
  };
  const step = (delta: number): WindowRequestV1 | undefined => {
    const own = edge(current);
    const neighbour = rows[current + delta];
    if (!own || (neighbour && own.owner.contains(neighbour))) return undefined;
    const position = own.position + (ascending ? delta : -delta);
    return position >= 1 && position <= own.total ? { owner: own.owner, position } : undefined;
  };
  switch (key) {
    case "ArrowDown": return step(1);
    case "ArrowUp": return step(-1);
    case "Home": {
      const first = edge(0);
      return first && (ascending ? first.offset > 0 : first.offset + first.length < first.total) ? { owner: first.owner, position: ascending ? 1 : first.total } : undefined;
    }
    case "End": {
      const last = edge(rows.length - 1);
      return last && (ascending ? last.offset + last.length < last.total : last.offset > 0) ? { owner: last.owner, position: ascending ? last.total : 1 } : undefined;
    }
    default: return undefined;
  }
}

const MOVE_KEYS: ReadonlySet<string> = new Set(["ArrowDown", "ArrowUp", "Home", "End"]);

function pressRow(row: HTMLElement, modifiers: Pick<MouseEventInit, "ctrlKey" | "metaKey" | "shiftKey">): void {
  row.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1, ...modifiers }));
}

/** ⌨️ Handles one keydown on a tree root; only keys that land on the row itself count, so controls inside a row keep their own keys. A key that would leave a virtual window for a row that is not mounted is handed to `seek` instead of moving focus. In a multiple selection Ctrl or Cmd+Space toggles the row and Shift with a move key ranges to the row it reaches, both as the click with that modifier does. Returns whether it handled the key. */
export function handleTreeKeyDownV1(root: Element, event: Pick<KeyboardEvent, "key" | "target" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey" | "preventDefault">, seek?: TreeWindowSeekV1): boolean {
  const target = event.target;
  if (!(target instanceof HTMLElement) || target.getAttribute("role") !== "treeitem" || event.altKey) return false;
  const multiple = root.getAttribute("aria-multiselectable") === "true", moves = MOVE_KEYS.has(event.key);
  const toggles = multiple && event.key === " " && (event.ctrlKey || event.metaKey) && !event.shiftKey, ranges = multiple && moves && event.shiftKey;
  if (event.metaKey ? !toggles : event.ctrlKey ? !toggles && !(moves && !event.shiftKey) : event.shiftKey && !moves) return false;
  if (!treeOwns(root, target)) return false;
  const elements = visibleTreeRowsV1(root);
  const current = elements.indexOf(target);
  const intent = treeNavigateV1(event.key, elements.map(rowOf), current);
  const request = seek === undefined || current < 0 ? undefined : windowRowRequest(root, elements, current, event.key);
  if (request !== undefined && seek!(request.owner, request.position)) {
    event.preventDefault();
    return true;
  }
  if (intent === null) return false;
  event.preventDefault();
  const element = elements[intent.index]!;
  if (intent.kind === "click") {
    if (toggles) pressRow(element, { ctrlKey: true, metaKey: true });
    else element.click();
    return true;
  }
  if (ranges && !elements.some((row) => row.getAttribute("aria-selected") === "true")) target.click();
  applyRovingTabindexV1(root, element);
  element.focus();
  if (ranges) pressRow(element, { shiftKey: true });
  return true;
}
