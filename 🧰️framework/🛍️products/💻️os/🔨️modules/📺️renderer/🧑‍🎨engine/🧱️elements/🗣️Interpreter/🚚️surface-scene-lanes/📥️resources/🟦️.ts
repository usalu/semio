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

/** 📥️ Reassembles contiguous segment pages and exposes text after the full lane digest agrees. A segment whose text `held` already has is not asked for, and a finished reading leaves `held` with exactly the segments of its lane, so an edit costs the segments it changed. */
export class SceneLaneResourceReader {
  private readonly fragments: string[] = [];
  private reader: WindowResourceReader | undefined;
  private completeText: string | undefined;

  private readonly lane: SceneResourceLane;
  private readonly held: Map<string, string>;
  constructor(lane: SceneResourceLane, held: Map<string, string> = new Map()) {
    this.lane = lane;
    this.held = held;
    this.advance();
  }

  get text(): string | undefined { return this.completeText; }
  get completedBytes(): number { return this.reader?.completedBytes ?? 0; }
  get request(): WindowResourcePage | undefined {
    const index = this.reader?.next;
    return index === undefined ? undefined : { resource: this.reader!.resource, index };
  }

  accept(page: WindowResourcePage, text: string): boolean {
    const reader = this.reader;
    if (!reader?.accept(page, text)) return false;
    if (reader.next !== undefined) return true;
    this.fragments.push(reader.take()!);
    this.advance();
    return true;
  }

  private advance(): void {
    for (;;) {
      const segment = this.lane.segments[this.fragments.length];
      if (!segment) break;
      const known = this.held.get(segmentContent(segment.page.resource.key));
      if (known === undefined) {
        this.reader = new WindowResourceReader(segment.page.resource);
        return;
      }
      this.fragments.push(known);
    }
    this.reader = undefined;
    if (windowResourceTextDigest(this.fragments) === this.lane.ref.hash) this.completeText = this.fragments.join("");
    this.held.clear();
    if (this.completeText !== undefined) this.lane.segments.forEach(({ page }, index) => this.held.set(segmentContent(page.resource.key), this.fragments[index]!));
    this.fragments.length = 0;
  }
}
