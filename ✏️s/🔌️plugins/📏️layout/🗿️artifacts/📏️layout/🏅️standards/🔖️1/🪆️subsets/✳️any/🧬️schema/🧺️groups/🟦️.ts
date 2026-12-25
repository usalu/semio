/** 🧺️ The TypeScript twin of the frame group rules: refusals, the groups a change leaves and the queries the editor reads. */
import type { Frame, FrameGroup } from "../📸️snapshot/🟦️.ts";
import { validatePageGroups } from "../✅️validation/🟦️.ts";

export type GroupChange =
  | { kind: "group"; id: string; name: string; parentId: string | null; targets: readonly string[] }
  | { kind: "ungroup"; id: string }
  | { kind: "rename"; id: string; name: string }
  | { kind: "join"; id: string; targets: readonly string[] }
  | { kind: "without"; frameId: string }
  | { kind: "set"; groups: readonly FrameGroup[] };
export interface GroupRefusal { code: "mutation.invariant" | "mutation.target-mismatch" | "mutation.target-missing"; message: string }

/** 🔠️ Code point order, which is how Rust compares ids. */
export function compareIds(left: string, right: string): number {
  const a = [...left], b = [...right];
  for (let at = 0; at < Math.min(a.length, b.length); at++) if (a[at] !== b[at]) return a[at]!.codePointAt(0)! - b[at]!.codePointAt(0)!;
  return a.length - b.length;
}

export const findGroup = (groups: readonly FrameGroup[], id: string): FrameGroup | undefined => groups.find(held => held.id === id);
export const directGroup = (groups: readonly FrameGroup[], frameId: string): FrameGroup | undefined => groups.find(held => held.frameIds.includes(frameId));

/** 🪆️ Whether the group `id` is `ancestor` or is nested in it. */
export function isWithin(groups: readonly FrameGroup[], id: string, ancestor: string): boolean {
  let cursor: string | null = id;
  for (let step = 0; step <= groups.length && cursor !== null; step++) {
    if (cursor === ancestor) return true;
    cursor = findGroup(groups, cursor)?.parentId ?? null;
  }
  return false;
}

export function holdsFrame(groups: readonly FrameGroup[], id: string, frameId: string): boolean {
  const direct = directGroup(groups, frameId);
  return direct !== undefined && isWithin(groups, direct.id, id);
}

/** 🎯️ The outermost group of the frame inside `container`: what a click on the frame selects. */
export function outerGroup(groups: readonly FrameGroup[], frameId: string, container: string | null): string | null {
  let unit: string | null = null, cursor = directGroup(groups, frameId);
  for (let step = 0; step <= groups.length; step++) {
    if (cursor === undefined) return container === null ? unit : null;
    if (cursor.id === container) return unit;
    unit = cursor.id;
    cursor = cursor.parentId === null ? undefined : findGroup(groups, cursor.parentId);
  }
  return null;
}

export function groupRefusal(groups: readonly FrameGroup[], frames: readonly Frame[], change: GroupChange): GroupRefusal | null {
  const refuse = (code: GroupRefusal["code"], message: string): GroupRefusal => ({ code, message });
  if (change.kind === "without") return null;
  if (change.kind === "set") { const message = validatePageGroups(change.groups, frames); return message === null ? null : refuse("mutation.invariant", message); }
  if (change.kind === "join") {
    if (change.targets.length === 0 || new Set(change.targets).size !== change.targets.length) return refuse("mutation.invariant", "A group takes distinct frames.");
    if (!findGroup(groups, change.id)) return refuse("mutation.target-missing", "The group does not exist.");
    if (change.targets.some(target => !frames.some(frame => frame.id === target))) return refuse("mutation.target-missing", "A frame to add does not exist on the page.");
    return change.targets.some(target => directGroup(groups, target)) ? refuse("mutation.target-mismatch", "A frame that is already grouped cannot join a group.") : null;
  }
  if (change.kind !== "group") return findGroup(groups, change.id) ? null : refuse("mutation.target-missing", "The group does not exist.");
  const { id, parentId, targets } = change;
  if (id.trim() === "" || targets.length === 0 || new Set(targets).size !== targets.length) return refuse("mutation.invariant", "A group needs an id and distinct frames.");
  if (findGroup(groups, id)) return refuse("mutation.target-mismatch", "A group with this id already exists.");
  if (parentId !== null && !findGroup(groups, parentId)) return refuse("mutation.target-missing", "The enclosing group does not exist.");
  if (targets.some(target => !frames.some(frame => frame.id === target))) return refuse("mutation.target-missing", "A frame to group does not exist on the page.");
  for (const target of targets) {
    if ((directGroup(groups, target)?.id ?? null) === parentId) continue;
    const unit = outerGroup(groups, target, parentId);
    if (unit === null) return refuse("mutation.target-mismatch", "Only frames of one enclosing group can be grouped.");
    if (frames.some(frame => holdsFrame(groups, unit, frame.id) && !targets.includes(frame.id))) return refuse("mutation.target-mismatch", "A group is grouped as a whole.");
  }
  return null;
}

const listed = (frameIds: readonly string[]): string[] => [...frameIds].sort(compareIds);

/** 🏗️ The groups an admitted change leaves, ascending by id with ascending frames. */
export function changedGroups(groups: readonly FrameGroup[], frames: readonly Frame[], change: GroupChange): FrameGroup[] {
  const copy = (held: FrameGroup, fields: Partial<FrameGroup> = {}): FrameGroup => ({ ...held, frameIds: [...held.frameIds], ...fields });
  if (change.kind === "set") return change.groups.map(held => copy(held));
  if (change.kind === "rename") return groups.map(held => copy(held, held.id === change.id ? { name: change.name } : {}));
  if (change.kind === "join") return groups.map(held => copy(held, held.id === change.id ? { frameIds: listed([...held.frameIds, ...change.targets]) } : {}));
  if (change.kind === "without") return groups.filter(held => frames.some(frame => frame.id !== change.frameId && holdsFrame(groups, held.id, frame.id))).map(held => copy(held, { frameIds: held.frameIds.filter(id => id !== change.frameId) }));
  if (change.kind === "ungroup") {
    const removed = findGroup(groups, change.id)!;
    return groups.filter(held => held.id !== change.id).map(held => copy(held, { parentId: held.parentId === change.id ? removed.parentId : held.parentId, frameIds: held.id === removed.parentId ? listed([...held.frameIds, ...removed.frameIds]) : [...held.frameIds] }));
  }
  const { id, name, parentId, targets } = change;
  const created: FrameGroup = { id, name, parentId, frameIds: listed(targets.filter(target => (directGroup(groups, target)?.id ?? null) === parentId)) };
  const others = groups.map(held => copy(held, {
    parentId: held.parentId === parentId && targets.some(target => holdsFrame(groups, held.id, target)) ? id : held.parentId,
    frameIds: held.id === parentId ? held.frameIds.filter(frameId => !targets.includes(frameId)) : [...held.frameIds],
  }));
  return [...others, created].sort((left, right) => compareIds(left.id, right.id));
}
