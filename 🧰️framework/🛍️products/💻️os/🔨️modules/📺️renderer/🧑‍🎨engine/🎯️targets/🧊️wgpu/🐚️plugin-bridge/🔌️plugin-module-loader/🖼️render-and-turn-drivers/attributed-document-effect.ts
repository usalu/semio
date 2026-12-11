import { DOCUMENT_ARCHIVE_MAXIMUM_BYTES } from "@semio-tech/framework/wire-contracts";
import { coerceWireBytes, wireHostEffect, type WireVariant } from "../../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";

export type WgpuAttributedDocumentEffect = Readonly<{ pack: Uint8Array; spr: Uint8Array; origin: Readonly<{ receiver: number; operation: string; generation: string; sequence: number; attempt: number }> }>;

function wireExtent(value: unknown): number | undefined {
  if (value instanceof Uint8Array || Array.isArray(value)) return value.length;
  if (ArrayBuffer.isView(value) && Object.prototype.toString.call(value) === "[object Uint8Array]") return value.byteLength;
  if (value && typeof value === "object") { const row = value as Record<string, unknown>; if (row.kind === "bytes" && Array.isArray(row.value)) return row.value.length; if (Array.isArray(row.data)) return row.data.length; }
  if (typeof value === "string" && value.length > Math.ceil(DOCUMENT_ARCHIVE_MAXIMUM_BYTES / 3) * 4) throw new Error("wgpu-document-effect.capacity");
  return undefined;
}

/** 📦️ Retains byte views and the complete operation authority without JSON conversion. */
export function wgpuAttributedDocumentEffectV1(raw: WireVariant, instanceId: number): WgpuAttributedDocumentEffect {
  const effect = wireHostEffect(raw), token = effect.operationOrigin;
  const valid = (value: number, max: number) => Number.isInteger(value) && value >= 0 && value <= max;
  if (effect.tag !== "load-document" || !token || token.receiver !== instanceId || !valid(token.receiver, 0xffffffff) || !valid(token.sequence, 0xffffffff) || !valid(token.attempt, 255) || token.attempt === 0 || typeof token.operation !== "bigint" || typeof token.generation !== "bigint" || token.operation < 0n || token.generation < 0n || token.operation > 0xffffffffffffffffn || token.generation > 0xffffffffffffffffn) throw new Error("wgpu-document-effect.owner-invalid");
  const payload = effect.val as { readonly docPack?: unknown; readonly spr?: unknown }, packLength = wireExtent(payload.docPack), sprLength = wireExtent(payload.spr);
  if ((packLength ?? 0) + (sprLength ?? 0) > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("wgpu-document-effect.capacity");
  const pack = coerceWireBytes(payload.docPack), spr = coerceWireBytes(payload.spr);
  if (pack.length + spr.length > DOCUMENT_ARCHIVE_MAXIMUM_BYTES) throw new Error("wgpu-document-effect.capacity");
  return { pack, spr, origin: { ...token, operation: token.operation.toString(), generation: token.generation.toString() } };
}
