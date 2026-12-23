/** 🫙️ Where the blob of a lower case hex BLAKE3 address lives, relative to its document folder (`🔣️.json`). */
export function blobRelativePath(address: string): string {
  if (!/^[0-9a-f]{64}$/.test(address)) throw new Error("blob address must be 64 lower case hex characters");
  return `.semio/blobs/${address.slice(0, 2)}/${address.slice(2)}`;
}
