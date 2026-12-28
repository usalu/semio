/** 🧹️ Closing a document lets go of its bytes: callbacks of earlier renders still point at the session entry. */
import { describe, expect, it } from "vitest";
import { releaseSessionBytesV1 } from "../../🧹️release.ts";
import row from "./🧫️fixtures/🔣️.json";

describe("a closed document session", () => {
  it(row.name, () => {
    const entry = { port: {}, pending: new Array(row.pending).fill({}), pendingBytes: row.pendingBytes, heldArchive: new Uint8Array(row.heldArchiveBytes) as Uint8Array | undefined };
    releaseSessionBytesV1(entry as never);
    expect({ heldArchive: entry.heldArchive ?? null, pendingBytes: entry.pendingBytes, pending: entry.pending.length, port: entry.port }).toEqual(row.after);
  });
});
