import { type SceneLane, type SceneLaneRef, type UiNodeRecord } from "@semio-tech/framework";
import { parseWindowResourcePage, windowResourceMatchesOwner, windowResourceTextDigest, WindowResourceReader, type WindowResourcePage } from "@semio-tech/ui-contract/window-resource";
import { type UiDocumentState } from "../../../📃️UiDocumentStore/🟦️.tsx";

type SceneResourceSegment = Readonly<{ carrier: UiNodeRecord; page: WindowResourcePage }>;
export type SceneResourceLane = Readonly<{ bodyKey: string; ref: SceneLaneRef; segments: readonly SceneResourceSegment[] }>;

/** 🪪️ Resolves all ordered segments only after their markers match the mounted surface and declared lane extent. */
export function findSceneLaneResources<S extends object>(record: UiNodeRecord, state: UiDocumentState, declared: readonly SceneLaneRef[], lanes: readonly SceneLane<S>[], windowId: string): SceneResourceLane[] {
  const resources: SceneResourceLane[] = [];
  for (const childId of record.children ?? []) {
    const child = state.nodes.get(childId);
    if (!child || !child.children?.length) continue;
    const lane = lanes.find(lane => lane.bodyKey === child.key);
    const ref = lane && declared.find(ref => ref.lane === lane.lane);
    if (!lane || !ref || !Number.isSafeInteger(ref.bytes) || ref.bytes <= 0 || !/^[0-9a-f]{16}$/u.test(ref.hash)) continue;
    const segments: SceneResourceSegment[] = [];
    let bytes = 0;
    for (const id of child.children) {
      const carrier = state.nodes.get(id);
      if (carrier?.component.type !== "container") break;
      const page = parseWindowResourcePage(carrier.key);
      if (!page || !windowResourceMatchesOwner(page.resource, windowId, `${record.key}/${lane.bodyKey}/${segments.length}`)) break;
      bytes += page.resource.bytes;
      if (bytes > ref.bytes) break;
      segments.push({ carrier, page });
    }
    if (segments.length === child.children.length && bytes === ref.bytes) resources.push({ bodyKey: lane.bodyKey, ref, segments });
  }
  return resources;
}

/** 🪪️ Names a segment by its text: `<digest>.<bytes>`, whichever position it holds in its lane. */
const segmentContent = (key: string): string => key.split(".").slice(-2).join(".");

/** 📥️ Reassembles the segments of one lane and exposes its text after the full lane digest agrees. Every segment whose text `held` lacks is asked for at once and may arrive in any order; a finished reading leaves `held` with exactly the segments of its lane, so an edit costs the segments it changed. */
export class SceneLaneResourceReader {
  private readonly fragments: (string | undefined)[] = [];
  private readonly readers = new Map<number, WindowResourceReader>();
  private completeText: string | undefined;

  private readonly lane: SceneResourceLane;
  private readonly held: Map<string, string>;
  constructor(lane: SceneResourceLane, held: Map<string, string> = new Map()) {
    this.lane = lane;
    this.held = held;
    lane.segments.forEach(({ page }, index) => {
      const known = held.get(segmentContent(page.resource.key));
      this.fragments.push(known);
      if (known === undefined) this.readers.set(index, new WindowResourceReader(page.resource));
    });
    this.finish();
  }

  get text(): string | undefined { return this.completeText; }
  /** 📏️ Bytes of the lane that are here, whole segments and the pages of the others. */
  get completedBytes(): number {
    return this.lane.segments.reduce((total, { page }, index) => total + (this.readers.get(index)?.completedBytes ?? (this.completeText !== undefined || this.fragments[index] !== undefined ? page.resource.bytes : 0)), 0);
  }
  /** 🙋️ The next page of every segment still missing, in lane order. */
  get requests(): readonly WindowResourcePage[] {
    return [...this.readers].sort(([left], [right]) => left - right).map(([, reader]) => ({ resource: reader.resource, index: reader.next! }));
  }
  get request(): WindowResourcePage | undefined { return this.requests[0]; }

  accept(page: WindowResourcePage, text: string): boolean {
    for (const [index, reader] of this.readers) {
      if (reader.resource.key !== page.resource.key) continue;
      if (!reader.accept(page, text)) return false;
      if (reader.next === undefined) {
        this.fragments[index] = reader.take()!;
        this.readers.delete(index);
        this.finish();
      }
      return true;
    }
    return false;
  }

  private finish(): void {
    if (this.readers.size > 0) return;
    const fragments = this.fragments as string[];
    if (windowResourceTextDigest(fragments) === this.lane.ref.hash) this.completeText = fragments.join("");
    this.held.clear();
    if (this.completeText !== undefined) this.lane.segments.forEach(({ page }, index) => this.held.set(segmentContent(page.resource.key), fragments[index]!));
  }
}
