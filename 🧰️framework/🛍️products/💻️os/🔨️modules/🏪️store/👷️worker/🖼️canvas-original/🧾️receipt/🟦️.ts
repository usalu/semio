/** 🧾️ The answer frames of a guest's document original read, the same whether a hub or this browser holds the original. */
const frame = (tag: number, length: number, owner: bigint): { bytes: Uint8Array; view: DataView } => {
  const bytes = new Uint8Array(length), view = new DataView(bytes.buffer);
  bytes[0] = tag;
  view.setBigUint64(1, owner, true);
  return { bytes, view };
};

export function originalPendingReceipt(owner: bigint, verified: number, total: number): Uint8Array {
  const { bytes, view } = frame(0, 25, owner);
  view.setBigUint64(9, BigInt(verified), true);
  view.setBigUint64(17, BigInt(total), true);
  return bytes;
}
export function originalOpenedReceipt(owner: bigint, length: number, hash: Uint8Array): Uint8Array {
  const { bytes, view } = frame(1, 49, owner);
  view.setBigUint64(9, BigInt(length), true);
  bytes.set(hash, 17);
  return bytes;
}
export function originalPageReceipt(owner: bigint, offset: number, data: ArrayLike<number>): Uint8Array {
  const { bytes, view } = frame(2, 19 + data.length, owner);
  view.setBigUint64(9, BigInt(offset), true);
  view.setUint16(17, data.length, true);
  bytes.set(data, 19);
  return bytes;
}
export const originalMissingReceipt = (linkKnown: boolean): Uint8Array => Uint8Array.of(3, Number(linkKnown));
export const originalClosedReceipt = (owner: bigint): Uint8Array => frame(4, 9, owner).bytes;
export const originalFailureReceipt = (code: number): Uint8Array => Uint8Array.of(5, code);
export const originalReconciledReceipt = (openRequest: bigint): Uint8Array => frame(6, 9, openRequest).bytes;
