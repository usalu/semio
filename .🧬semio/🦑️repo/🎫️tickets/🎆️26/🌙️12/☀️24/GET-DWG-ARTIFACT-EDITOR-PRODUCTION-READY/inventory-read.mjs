import {open} from "node:fs/promises";

export const INVENTORY_LIMIT = 8 * 1024 * 1024;

/** 📏️ Reads at most the permitted inventory bytes plus one overflow witness. */
export async function readInventory(path) {
  const file = await open(path, "r");
  try { return await readInventoryFile(file); } finally { await file.close(); }
}

export async function readInventoryFile(file) {
    const stat = await file.stat();
    if (!stat.isFile() || stat.size > INVENTORY_LIMIT) throw Error("DWG inventory exceeds transport limit");
    const bytes = Buffer.alloc(INVENTORY_LIMIT + 1);
    let length = 0;
    while (length < bytes.length) {
      const result = await file.read(bytes, length, bytes.length - length, length);
      if (!result.bytesRead) break;
      length += result.bytesRead;
    }
    if (length > INVENTORY_LIMIT) throw Error("DWG inventory exceeds transport limit");
    return new TextDecoder("utf-8", {fatal:true,ignoreBOM:true}).decode(bytes.subarray(0, length));
}
