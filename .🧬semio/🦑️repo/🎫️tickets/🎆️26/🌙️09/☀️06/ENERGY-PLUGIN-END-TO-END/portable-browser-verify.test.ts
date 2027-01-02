import {expect, test} from "bun:test";
import {storeImportedDocumentV1} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/📥️imported/🟦️.ts";

test("fresh committed bytes are checked inside the real imported-document rollback", async () => {
  for (const kind of ["valid", "recovered", "revision", "absent", "verify-fails", "cancel-after-read", "write-fails"]) {
    const signal = new AbortController(), events: string[] = [], committed = Uint8Array.of(7, 9);
    const result = storeImportedDocumentV1({
      list: async () => [], create: async () => "new-key", archive: async () => Uint8Array.of(1), references: async () => [],
      write: async key => {
        events.push("write:" + key);
        const written = kind === "write-fails" ? {ok: false as const, reason: "conflict"} : {ok: true as const, revision: 4};
        if (!written.ok) return written;
        signal.signal.throwIfAborted(); events.push("read:" + key);
        const stored = kind === "absent" ? null : {recovered: kind === "recovered", revision: kind === "revision" ? 5 : 4, bytes: committed};
        if (kind === "cancel-after-read") signal.abort();
        signal.signal.throwIfAborted();
        if (!stored || stored.recovered || stored.revision !== written.revision) throw Error("browser-document.stored-verification-unavailable");
        events.push("verify:" + [...stored.bytes].join(","));
        if (kind === "verify-fails") throw Error("refused");
        signal.signal.throwIfAborted(); return written;
      },
      publish: async () => {events.push("index"); return true;},
      discard: async key => {events.push("discard:" + key);},
    }, "fixture");
    if (kind === "valid") {expect(await result).toBe("new-key");expect(events).toEqual(["write:new-key", "read:new-key", "verify:7,9", "index"]);}
    else {await expect(result).rejects.toThrow();expect(events.at(-1)).toBe("discard:new-key");expect(events).not.toContain("index");}
  }
});
