/** 📦️ Ticket-only owned worker messages; no rendering-library types cross the boundary. */
export type SurfaceBvhRequest = { positions: Float32Array; indices: Uint16Array | Uint32Array; groups: (number | undefined)[][]; range: number[]; maximumResultBytes: number };
export type SurfaceBvhReply = { ok: true; data: { version: number; roots: ArrayBuffer[]; index: null; indirectBuffer: Uint16Array | Uint32Array | null } } | { ok: false; error: string };
