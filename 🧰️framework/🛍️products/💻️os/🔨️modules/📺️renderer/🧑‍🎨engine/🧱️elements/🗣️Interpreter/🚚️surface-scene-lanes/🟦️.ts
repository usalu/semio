/** 🚚️ The last complete text of each surface scene-lane carrier, keyed by the producer's content hash, with its bounded cache and lane text assembly.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | Interpreter}; importers import this module directly.
 */

import { packedTextLeaf } from "../../🔌️PluginRuntime/🧳️packed-text/🟦️.ts";
import { rememberCanvas2dLayerChunks, type SceneLane, type SceneLaneRef, sceneOverlayLaneText } from "@semio-tech/framework";
import { type UiDocumentState } from "../../📃️UiDocumentStore/🟦️.tsx";
import { type UiNodeId, type UiNodeRecord } from "@semio-tech/framework";
import { WINDOW_RESOURCE, windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";

//#region 🔖️UiInterpreter
//#region SurfaceBridge
//#region 🚚️SurfaceSceneLanes
/** 🚚️ Last COMPLETE text of one `${nodeId}:${lane}` carrier, keyed by the producer's own content
 * hash. Two jobs, both load-bearing:
 *
 * 1. **Incremental per lane.** A lane whose hash is unchanged is never re-walked or re-concatenated,
 *    so a camera nudge on a 57 KB Nakagin world costs one map lookup per lane instead of 57 KB of
 *    string building — which matters because the spine changes on every frame the camera moves while
 *    `instances` changes only when the document does.
 * 2. **Partial arrival.** A surface tree larger than `SURFACE_RECONCILE_PAGE_BYTES` arrives across
 *    several patches, so a spine can land before the leaves it declares. A lane whose concatenation
 *    does not yet match the declared byte length is omitted when its hash changed (a document swap
 *    must not keep serving the previous fixture) and is served from cache only when the hash still
 *    matches — never as truncated JSON that would parse to nothing.
 *
 * Bounded by {@link SURFACE_SCENE_LANE_CACHE_ENTRIES} with plain insertion-order eviction — an entry
 * is one lane of one live surface node, and a torn-down document simply stops touching its own. */
const SURFACE_SCENE_LANE_CACHE_ENTRIES = 512;
const CANVAS_LAYERS_BODY_KEY = "framework.scene.canvas2d.layers";
export const surfaceSceneLaneCache = new Map<string, { readonly hash: string; readonly text: string; readonly verified?: boolean }>();

function rememberSurfaceSceneLane(key: string, hash: string, text: string, verified: boolean): void {
  surfaceSceneLaneCache.delete(key);
  surfaceSceneLaneCache.set(key, { hash, text, verified });
  while (surfaceSceneLaneCache.size > SURFACE_SCENE_LANE_CACHE_ENTRIES) {
    const oldest = surfaceSceneLaneCache.keys().next();
    if (oldest.done) break;
    surfaceSceneLaneCache.delete(oldest.value);
  }
}

/** 📏️ UTF-8 length of a JS string without allocating a `Uint8Array` — the producer counts lane bytes
 * in UTF-8 (`String::len` in Rust), so a lane carrying a German label must be compared in the same
 * unit or its completeness check would never agree. */
export function utf8ByteLength(value: string): number {
  let bytes = 0;
  for (let index = 0; index < value.length; index += 1) {
    const code = value.charCodeAt(index);
    if (code < 0x80) bytes += 1;
    else if (code < 0x800) bytes += 2;
    else if (code >= 0xd800 && code <= 0xdbff && value.charCodeAt(index + 1) >= 0xdc00 && value.charCodeAt(index + 1) <= 0xdfff) {
      bytes += 4;
      index += 1;
    } else bytes += 3;
  }
  return bytes;
}

/** 🧩️ Depth-first concatenation of every packed `text` leaf (`value` then sorted `dataAttributes`) under `root` — the exact inverse of the plugin
 * host's `paged_text_carrier`, and the same walk `sectionValueFromBuiltNode` does for a reserved
 * refresh section. */
export function surfaceSceneLaneText(state: UiDocumentState, root: UiNodeRecord): string {
  return surfaceSceneLaneChunks(state, root).join("");
}

/** 🧱️ The packed text leaves and, for resource pages, their producer completion seal. */
function collectSceneLane(state: UiDocumentState, root: UiNodeRecord, inspect: boolean): { chunks: string[]; sealed: boolean } {
  const chunks: string[] = [];
  const stack: UiNodeId[] = [...(root.children ?? [])].reverse();
  const seen = inspect ? new Set<UiNodeId>() : undefined;
  let complete = true;
  let sealCount = 0;
  let sealIndex = -1;
  let seals = 0;
  while (stack.length > 0) {
    const id = stack.pop()!;
    const record = state.nodes.get(id);
    if (!record || seen?.has(id)) { complete = false; continue; }
    seen?.add(id);
    if (record.component.type === "text" && typeof record.component.value === "string") {
      chunks.push(packedTextLeaf(record.component.value, record.component.dataAttributes));
      if (inspect && record.key.startsWith(WINDOW_RESOURCE.scenePageSealPrefix)) {
        const count = record.key.slice(WINDOW_RESOURCE.scenePageSealPrefix.length);
        if (/^[1-9][0-9]*(?![\s\S])/.test(count) && Number.isSafeInteger(Number(count))) { sealCount = Number(count); sealIndex = chunks.length; seals += 1; }
        else complete = false;
      }
    } else if (inspect && record.component.type !== "container") complete = false;
    for (let index = (record.children ?? []).length - 1; index >= 0; index -= 1) stack.push(record.children[index]!);
  }
  return { chunks, sealed: complete && seals === 1 && sealIndex === chunks.length && sealCount === chunks.length };
}

function surfaceSceneLaneChunks(state: UiDocumentState, root: UiNodeRecord): string[] {
  return collectSceneLane(state, root, false).chunks;
}

/** 🪡️ Inspects one paged carrier in a single traversal while retaining its exact text. */
export function inspectScenePage(state: UiDocumentState, root: UiNodeRecord): { text: string; sealed: boolean } {
  const { chunks, sealed } = collectSceneLane(state, root, true);
  return { text: chunks.join(""), sealed };
}

/** 📦️ Resolves a complete named carrier beneath this record. */
export function retainedTextBody(read: (id: UiNodeId) => UiNodeRecord | undefined, record: UiNodeRecord, key: string, bytes: number): string | undefined {
  const child = record.children?.map(read).find(child => child?.key === key);
  if (!child) return undefined;
  const seen = new Set<UiNodeId>();
  const stack = [...(child.children ?? [])].reverse();
  const pages: string[] = [];
  while (stack.length > 0) {
    const id = stack.pop()!;
    const page = read(id);
    if (!page || seen.has(id)) return undefined;
    seen.add(id);
    if (page.component.type === "text") pages.push(packedTextLeaf(page.component.value, page.component.dataAttributes));
    else if (page.component.type !== "container") return undefined;
    for (let i = (page.children ?? []).length - 1; i >= 0; i--) stack.push(page.children[i]!);
  }
  const payload = pages.join("");
  return utf8ByteLength(payload) === bytes ? payload : undefined;
}

/** 🫧️ The last complete payload of an OVERLAY carrier. The carrier text is self-describing (`<utf8 byte length>\n<payload>`) because an overlay lane has no manifest entry to check it against, so a text that has not fully arrived falls back to the previous complete payload instead of being served truncated. */
function overlayLaneText(state: UiDocumentState, child: UiNodeRecord, cacheKey: string): string | undefined {
  const payload = sceneOverlayLaneText(surfaceSceneLaneText(state, child));
  if (payload === undefined) return surfaceSceneLaneCache.get(cacheKey)?.text;
  rememberSurfaceSceneLane(cacheKey, "overlay", payload, false);
  return payload;
}

/** 🚚️ Collects one paged surface's arrived lane texts, keyed by reserved carrier key, ready for
 * `sceneFromLanes` over the same `lanes` table. A lane the spine does not declare is ignored, except
 * an overlay lane, which has no manifest entry and is read from its self-describing carrier; a lane
 * that is declared but not yet fully arrived falls back to its last complete text, or is omitted when
 * there is none. */
export function surfaceLaneTexts<S extends object>(record: UiNodeRecord, state: UiDocumentState, declared: readonly SceneLaneRef[], lanes: readonly SceneLane<S>[]): ReadonlyMap<string, string> {
  const texts = new Map<string, string>();
  const refByLane = new Map(declared.map((ref) => [ref.lane, ref]));
  const canvasWithRasters = refByLane.has("rasterSources");
  for (const childId of record.children ?? []) {
    const child = state.nodes.get(childId);
    if (!child) continue;
    const lane = lanes.find((entry) => entry.bodyKey === String(child.key));
    if (lane?.overlay) {
      const text = overlayLaneText(state, child, `${record.id}:${lane.lane}`);
      if (text !== undefined) texts.set(lane.bodyKey, text);
      continue;
    }
    const ref = lane && refByLane.get(lane.lane);
    if (!lane || !ref) continue;
    if (child.children?.some(id => state.nodes.get(id)?.key.startsWith(WINDOW_RESOURCE.prefix))) continue;
    const cacheKey = `${record.id}:${lane.lane}`;
    const cached = surfaceSceneLaneCache.get(cacheKey);
    const verify = lane.lane === "selection" || (canvasWithRasters && (lane.lane === "layers" || lane.lane === "rasterSources"));
    if (cached?.hash === ref.hash && (!verify || cached.verified)) {
      texts.set(lane.bodyKey, cached.text);
      continue;
    }
    const chunks = surfaceSceneLaneChunks(state, child);
    const text = chunks.join("");
    const complete = utf8ByteLength(text) === ref.bytes;
    if (verify ? complete && windowResourceTextDigest([text]) === ref.hash : complete || (text.length > 0 && lane.optional)) {
      rememberSurfaceSceneLane(cacheKey, ref.hash, text, verify);
      if (lane.bodyKey === CANVAS_LAYERS_BODY_KEY) rememberCanvas2dLayerChunks(text, chunks);
      texts.set(lane.bodyKey, text);
    }
  }
  return texts;
}
//#endregion 🚚️SurfaceSceneLanes
//#endregion SurfaceBridge
//#endregion 🔖️UiInterpreter
