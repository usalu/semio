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

/** 📥️ Reassembles contiguous segment pages and exposes text after the full lane digest agrees. */
export class SceneLaneResourceReader {
  private readonly fragments: string[] = [];
  private reader: WindowResourceReader | undefined;
  private completeText: string | undefined;

  private readonly lane: SceneResourceLane;
  constructor(lane: SceneResourceLane) {
    this.lane = lane;
    this.reader = new WindowResourceReader(lane.segments[0]!.page.resource);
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
    const next = this.lane.segments[this.fragments.length];
    this.reader = next ? new WindowResourceReader(next.page.resource) : undefined;
    if (!next && windowResourceTextDigest(this.fragments) === this.lane.ref.hash) this.completeText = this.fragments.join("");
    if (!next) this.fragments.length = 0;
    return true;
  }
}
