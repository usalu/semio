export type ActorSurfaceViewReceipt = Readonly<{
  lifetime: Readonly<{ activationGeneration: bigint; instanceId: number; guestLifetime: bigint }>;
  surface: string;
  viewSequence: bigint;
  revision: bigint;
  disposition: "changed" | "unchanged";
}>;

export const SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES = 512;
export const SURFACE_VIEW_RECEIPT_MAXIMUM_BYTES = 561;
const max = (1n << 64n) - 1n;

export function encodeActorSurfaceViewReceipt(value: ActorSurfaceViewReceipt): Uint8Array {
  const { lifetime, viewSequence, revision, disposition } = value;
  const surface = new TextEncoder().encode(value.surface);
  if (lifetime.activationGeneration <= 0n || lifetime.activationGeneration > max || lifetime.guestLifetime <= 0n || lifetime.guestLifetime > max ||
      !Number.isInteger(lifetime.instanceId) || lifetime.instanceId < 0 || lifetime.instanceId > 0xffffffff ||
      viewSequence < 0n || viewSequence > max || revision < 0n || revision > max ||
      (disposition !== "changed" && disposition !== "unchanged") || !value.surface.startsWith(String(lifetime.instanceId) + ":") || value.surface.length === String(lifetime.instanceId).length + 1 || surface.length === 0 || surface.length > SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES ||
      surface.some(byte => byte < 32 || byte === 127) || new TextDecoder("utf-8", { fatal: true }).decode(surface) !== value.surface) throw new Error("surface-view.invalid-authority");
  const bytes: number[] = [1];
  const write = (value: bigint) => { do { const byte = Number(value & 127n); value >>= 7n; bytes.push(byte | (value === 0n ? 0 : 128)); } while (value !== 0n); };
  for (const value of [lifetime.activationGeneration, BigInt(lifetime.instanceId), lifetime.guestLifetime, viewSequence, revision]) write(value);
  bytes.push(disposition === "changed" ? 1 : 0);
  write(BigInt(surface.length));
  bytes.push(...surface);
  return Uint8Array.from(bytes);
}

export function decodeActorSurfaceViewReceipt(bytes: Uint8Array): ActorSurfaceViewReceipt {
  if (bytes.length === 0 || bytes.length > SURFACE_VIEW_RECEIPT_MAXIMUM_BYTES || bytes[0] !== 1) throw new Error("surface-view.envelope");
  let at = 1;
  const read = (): bigint => {
    let value = 0n;
    for (let index = 0; index < 10; index++) {
      const byte = bytes[at++];
      if (byte === undefined || (index === 9 && (byte & 126) !== 0)) throw new Error("surface-view.integer");
      value |= BigInt(byte & 127) << BigInt(index * 7);
      if ((byte & 128) === 0) { if (index > 0 && byte === 0) throw new Error("surface-view.noncanonical"); return value; }
    }
    throw new Error("surface-view.integer");
  };
  const activationGeneration = read(), instance = read(), guestLifetime = read(), viewSequence = read(), revision = read();
  const disposition = bytes[at++];
  if (disposition !== 0 && disposition !== 1) throw new Error("surface-view.disposition");
  const length = read();
  if (length === 0n || length > BigInt(SURFACE_VIEW_RECEIPT_SURFACE_MAXIMUM_BYTES) || at + Number(length) !== bytes.length) throw new Error("surface-view.extent");
  const surface = new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(at));
  const result: ActorSurfaceViewReceipt = { lifetime: { activationGeneration, instanceId: Number(instance), guestLifetime }, surface, viewSequence, revision, disposition: disposition === 1 ? "changed" : "unchanged" };
  encodeActorSurfaceViewReceipt(result);
  return result;
}
