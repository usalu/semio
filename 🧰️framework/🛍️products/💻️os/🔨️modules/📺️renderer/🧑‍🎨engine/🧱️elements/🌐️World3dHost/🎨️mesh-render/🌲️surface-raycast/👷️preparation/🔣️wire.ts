/** 📦️ Owned messages for surface hierarchy preparation. */
export type SurfaceRequestV1 = { positions: Float32Array; indices: Uint32Array; groups: (number | undefined)[][]; range: number[]; maximumResultBytes: number };
export type SurfaceReplyV1 = { ok: true; data: { version: number; roots: ArrayBuffer[]; index: null; indirectBuffer: Uint16Array | Uint32Array | null } } | { ok: false; error: string };
