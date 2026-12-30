import { treeOwns } from "../ownership.ts";

/** 🧹️ A drag that starts on a toggle row action sweeps the same action of the rows it passes and commits them once on
 * release. Dragging back shrinks the sweep, Escape or a lost pointer drops it, and a release on the pressed button alone
 * stays an ordinary click. */

export type TreeRowActionSweepV1 = Readonly<{ key: string; member: string; commit: (members: readonly string[]) => void }>;

const SWEEP = "data-row-action-sweep";
const MEMBER = "data-row-action-member";
const SWEPT = "data-swept";

/** 📏️ The members from `start` to `current` in row order, the pressed one first. */
export function sweptRangeV1(members: readonly string[], start: string, current: string): readonly string[] {
  const from = members.indexOf(start), to = members.indexOf(current);
  if (from < 0 || to < 0) return [start];
  return from <= to ? members.slice(from, to + 1) : members.slice(to, from + 1).reverse();
}

/** 🏷️ The DOM marks a sweepable button carries. */
export function treeRowActionSweepAttributesV1(sweep: TreeRowActionSweepV1 | undefined): Record<string, string> {
  return sweep ? { [SWEEP]: sweep.key, [MEMBER]: sweep.member } : {};
}

/** 🧹️ Follows one press on `start` until release, marking the swept buttons as it goes. */
export function startTreeRowActionSweepV1(start: HTMLElement, pointerId: number, sweep: TreeRowActionSweepV1): void {
  const document = start.ownerDocument;
  const root = start.closest('[role="tree"]') ?? document.body;
  const buttons = (): HTMLElement[] => [...root.querySelectorAll<HTMLElement>(`[${SWEEP}]`)].filter((button) => button.getAttribute(SWEEP) === sweep.key && treeOwns(root, button));
  const available = (button: HTMLElement) => !button.closest(':disabled, [aria-disabled="true"], [inert], [hidden]');
  if (!available(start)) return;
  let range: readonly string[] = [sweep.member];
  const paint = (): void => { for (const button of buttons()) button.toggleAttribute(SWEPT, range.length > 1 && range.includes(button.getAttribute(MEMBER) ?? "")); };
  const move = (event: PointerEvent): void => {
    if (event.pointerId !== pointerId) return;
    const row = document.elementFromPoint(event.clientX, event.clientY)?.closest('[role="treeitem"]');
    const enabled = buttons().filter(available);
    const button = row && enabled.find((candidate) => candidate.closest('[role="treeitem"]') === row);
    if (!button) return;
    range = sweptRangeV1(enabled.map((candidate) => candidate.getAttribute(MEMBER) ?? ""), sweep.member, button.getAttribute(MEMBER) ?? "");
    paint();
  };
  const swallow = (event: Event): void => { event.preventDefault(); event.stopPropagation(); };
  const end = (commit: boolean): void => {
    document.removeEventListener("pointermove", move, true);
    document.removeEventListener("pointerup", up, true);
    document.removeEventListener("pointercancel", cancel, true);
    document.removeEventListener("keydown", escape, true);
    const members = new Set(buttons().filter(available).map(button => button.getAttribute(MEMBER)));
    const swept = range.filter(member => members.has(member));
    range = [];
    paint();
    if (swept.length < 2) return;
    start.addEventListener("click", swallow, { capture: true, once: true });
    setTimeout(() => start.removeEventListener("click", swallow, true), 0);
    if (commit && swept[0] === sweep.member) sweep.commit(swept);
  };
  const up = (event: PointerEvent): void => { if (event.pointerId === pointerId) end(true); };
  const cancel = (event: PointerEvent): void => { if (event.pointerId === pointerId) end(false); };
  const escape = (event: KeyboardEvent): void => {
    if (event.key !== "Escape") return;
    swallow(event);
    end(false);
  };
  if (start.hasPointerCapture?.(pointerId)) start.releasePointerCapture(pointerId);
  document.addEventListener("pointermove", move, true);
  document.addEventListener("pointerup", up, true);
  document.addEventListener("pointercancel", cancel, true);
  document.addEventListener("keydown", escape, true);
}
