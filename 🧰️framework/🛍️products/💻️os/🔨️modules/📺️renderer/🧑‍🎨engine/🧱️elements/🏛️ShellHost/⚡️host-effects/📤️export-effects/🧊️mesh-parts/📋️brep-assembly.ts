import { BREP_ASSEMBLY_EXTENSION, MAX_BREP_ASSEMBLY_PARTS, brepAssemblyParts, validateBrepAssemblyOwnership, type BrepAssemblyPart } from "../../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-assembly.ts";
import { GLB_BREP_SOURCE_EXTENSION, GLB_BREP_TOPOLOGY_EXTENSION, MAX_BREP_SOURCE_BYTES, MAX_BREP_TOPOLOGY_BYTES, brepAttachmentIndex, brepAttachmentRangesOverlap, isBrepSourceCarrier } from "../../../../../../../../../../🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/glb-attachments.ts";
import { decodePayload } from "../../../../../../../../../../🔨️modules/🖱️ui/🎬️scene/📐️math/🧊️brep/🟦️.ts";

type Json = Record<string, any>;
type Attachments = { readonly single?: Omit<BrepAssemblyPart, "node">; readonly parts?: readonly BrepAssemblyPart[] };
const invalid = () => { throw new Error("mesh-parts.brep-assembly"); };

/** 🎟️ Validates one model's BRep claims before any merged document is produced. */
export async function readBrepAttachments(document: Json, buffers: readonly Uint8Array[], pace: () => Promise<void>): Promise<Attachments> {
  const ext = document.extensions ?? {};
  const source = brepAttachmentIndex(ext[GLB_BREP_SOURCE_EXTENSION]);
  const topology = brepAttachmentIndex(ext[GLB_BREP_TOPOLOGY_EXTENSION]);
  const parts = brepAssemblyParts(ext[BREP_ASSEMBLY_EXTENSION]);
  if (parts && (source !== undefined || topology !== undefined)) return invalid();
  if (!parts && source === undefined && topology === undefined) return {};
  const single = !parts ? { ...(source === undefined ? {} : { sourceBufferView: source }), ...(topology === undefined ? {} : { topologyBufferView: topology }) } : undefined;
  const rows = parts ?? [{ node: (document.nodes ?? []).length, ...single }];
  if (rows.length > MAX_BREP_ASSEMBLY_PARTS) return invalid();
  if (single && (!Array.isArray(document.scenes) || !Array.isArray(document.scenes[document.scene ?? 0]?.nodes))) return invalid();
  const graph = single ? { ...document, nodes: [...(document.nodes ?? []), { children: document.scenes?.[document.scene ?? 0]?.nodes }], scenes: [{ nodes: [rows[0]!.node] }], scene: 0 } : document;
  validateBrepAssemblyOwnership(graph, rows);
  const ranges: { buffer: number; byteOffset: number; byteLength: number }[] = [];
  let total = 0;
  for (const row of rows) for (const [kind, index] of [["source", row.sourceBufferView], ["topology", row.topologyBufferView]] as const) {
    if (index === undefined) continue;
    await pace();
    const view = document.bufferViews?.[index];
    const offset = view?.byteOffset ?? 0, length = view?.byteLength, buffer = view?.buffer;
    if (!view || !Number.isSafeInteger(buffer) || buffer < 0 || !Number.isSafeInteger(offset) || offset < 0 || !Number.isSafeInteger(length) || length <= 0 || view.byteStride != null || view.extensions?.EXT_meshopt_compression || length > (kind === "source" ? MAX_BREP_SOURCE_BYTES : MAX_BREP_TOPOLOGY_BYTES) || !buffers[buffer] || offset + length > buffers[buffer]!.length) return invalid();
    const range = { buffer, byteOffset: offset, byteLength: length };
    ranges.push(range);
    total += length;
    if (total > 64 * 1024 * 1024) return invalid();
    const bytes = buffers[buffer]!.subarray(offset, offset + length);
    if (kind === "source") { if (!isBrepSourceCarrier(bytes)) return invalid(); }
    else decodePayload(bytes);
  }
  ranges.sort((a, b) => a.buffer - b.buffer || a.byteOffset - b.byteOffset);
  for (let i = 1; i < ranges.length; i++) {
    const left = ranges[i - 1]!, right = ranges[i]!;
    if (left.buffer === right.buffer && brepAttachmentRangesOverlap(left, right)) return invalid();
  }
  return { single, parts };
}
