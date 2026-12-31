import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { semioSchemaAjvV1 } from "@semio-tech/framework/schema/oracles/validator";
import { loadKeptReadbackV1, matchLoadedArchiveV1 } from "../🟦️.ts";
import cases from "./🧫️cases.json" with { type: "json" };
import schema from "./🧫️cases.schema.json" with { type: "json" };

test("only the exact live loaded archive is reusable", async () => {
  expect(semioSchemaAjvV1({ strict: true }).validate(schema, cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of cases) {
      const plugin = {}, other = {};
      const proof = { bytes: Uint8Array.from(row.loaded), documentId: row.document, instanceId: row.instance, plugin, current: () => row.current };
      const input = { bytes: Uint8Array.from(row.incoming), documentId: row.incomingDocument, instanceId: row.incomingInstance, plugin: row.incomingPlugin === row.plugin ? plugin : other, current: () => true };
      const result = await matchLoadedArchiveV1(proof, input, async () => {});
      const oracle = db.query("SELECT CASE WHEN NOT ?1 THEN 'retired' WHEN ?2 = ?3 AND ?4 = ?5 AND ?6 = ?7 AND ?8 = ?9 THEN 'same' ELSE 'different' END AS result").get(Number(row.current), row.document, row.incomingDocument, row.instance, row.incomingInstance, row.plugin, row.incomingPlugin, proof.bytes, input.bytes) as { result: string };
      expect(oracle.result).toBe(row.expected);
      expect(result).toBe(row.expected);
    }
  } finally { db.close(); }
});

test("retirement during chunked comparison cannot reuse or reload", async () => {
  const plugin = {};
  const bytes = new Uint8Array(65_537).fill(1);
  let current = true;
  const owner = { bytes, documentId: "d", instanceId: 1, plugin, current: () => current };
  expect(await matchLoadedArchiveV1(owner, owner, async () => { current = false; })).toBe("retired");
});

test("reuse and fallback both retire, bind and verify through the lifecycle", async () => {
  const plugin = {};
  let current = true, invalid = false;
  const loaded = { bytes: Uint8Array.of(1, 2), documentId: "d", instanceId: 7, plugin, current: () => current };
  const calls: string[] = [];
  const lifecycle = async (choose?: (native: () => Promise<void>) => Promise<void>) => {
    calls.push("retire");
    const native = async () => { calls.push("native-load"); };
    if (choose) await choose(native); else await native();
    if (invalid) return false;
    calls.push("bind");
    return true;
  };
  const identity = async () => { calls.push("identity"); };
  const verify = async () => { calls.push("whole-and-windows"); return true; };
  const invalidate = () => { invalid = true; };
  expect(await loadKeptReadbackV1(loaded, loaded, lifecycle, identity, verify, invalidate)).toBe(true);
  expect(calls).toEqual(["retire", "identity", "bind", "whole-and-windows"]);
  calls.length = 0;
  expect(await loadKeptReadbackV1(loaded, { ...loaded, bytes: Uint8Array.of(1, 3) }, lifecycle, identity, verify, invalidate)).toBe(true);
  expect(calls).toEqual(["retire", "native-load", "bind", "whole-and-windows"]);
  calls.length = 0;
  expect(await loadKeptReadbackV1(loaded, loaded, lifecycle, async () => { current = false; }, verify, invalidate)).toBe(false);
  expect(calls).toEqual(["retire"]);
  current = true; invalid = false;
  await expect(loadKeptReadbackV1(loaded, loaded, lifecycle, async () => { throw new Error("identity"); }, verify, invalidate)).rejects.toThrow("identity");
  await expect(loadKeptReadbackV1(loaded, loaded, lifecycle, identity, async () => { throw new Error("incomplete"); }, invalidate)).rejects.toThrow("incomplete");
});

test("the real attachment lane binds exact reuse and refuses an invalidated owner", async () => {
  const { DocumentAttachmentLaneV1, replaceAttachedDocumentV1 } = await import("../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
  const calls: string[] = [];
  const lane = new DocumentAttachmentLaneV1(async () => { calls.push("detach"); });
  const plugin = {};
  let current = true, invalid = false;
  const witness = { bytes: Uint8Array.of(7), documentId: "d", instanceId: 1, plugin, current: () => current };
  const lifecycle = async (choose?: (native: () => Promise<void>) => Promise<void>) => {
    const exact = () => current && !invalid;
    await replaceAttachedDocumentV1(lane, "owner", exact, {
      retired: undefined,
      load: async () => { if (choose) await choose(async () => { calls.push("native"); }); else calls.push("native"); },
      bind: async () => { calls.push("bind"); },
    });
    return exact();
  };
  expect(await loadKeptReadbackV1(witness, witness, lifecycle, async () => { calls.push("identity"); }, async () => { calls.push("verify"); return true; }, () => { invalid = true; })).toBe(true);
  expect(calls).toEqual(["identity", "bind", "verify"]);
  calls.length = 0;
  expect(await loadKeptReadbackV1(witness, witness, lifecycle, async () => { current = false; }, async () => { calls.push("verify"); return true; }, () => { invalid = true; })).toBe(false);
  expect(calls).toEqual(["detach"]);
});

test("exact reuse completes the real read-back route including history and refresh", async () => {
  const { DocumentAttachmentLaneV1, FolderArchivePersistenceV1, FolderReadBackRouteV1, replaceAttachedDocumentV1 } = await import("../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
  const calls: string[] = [];
  const persistence = new FolderArchivePersistenceV1(async () => { calls.push("save"); });
  const route = new FolderReadBackRouteV1<Uint8Array>(persistence);
  const lane = new DocumentAttachmentLaneV1(async () => { calls.push("detach-port"); });
  const plugin = {};
  const bytes = Uint8Array.of(7);
  let invalid = false;
  const witness = { bytes, documentId: "d", instanceId: 1, plugin, current: () => !invalid };
  const outcome = await route.archive(bytes, () => !invalid, {
    load: async () => loadKeptReadbackV1(witness, witness, async choose => {
      await replaceAttachedDocumentV1(lane, "owner", () => !invalid, {
        retired: undefined,
        load: async () => { if (choose) await choose(async () => { calls.push("native"); }); else calls.push("native"); },
        bind: async () => { calls.push("bind"); },
      });
      return !invalid;
    }, async () => { calls.push("identity"); }, async () => { calls.push("whole-and-windows"); return true; }, () => { invalid = true; }),
    history: async () => { calls.push("history"); },
    refresh: async () => { calls.push("refresh"); },
    merge: async () => { calls.push("merge"); return { kind: "merged", merged: 0, ahead: 0 }; },
    cancelled: () => false,
    detach: async () => { calls.push("detach-folder"); },
  });
  expect(outcome).toBe("held");
  expect(persistence.writable).toBe(true);
  expect(calls).toEqual(["identity", "bind", "whole-and-windows", "history", "refresh"]);
});

test("a cancelled owner after shelf read applies no window configs", async () => {
  const { createKeptWindowConfigsV1 } = await import("../../../💾️kept-view/🪟️window-configs/🟦️.ts");
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  let current = true;
  const calls: string[] = [];
  const shelf = { get: async () => { await gate; return [{ window_id: "a", window_kind_id: "a", envelope_pack: new Uint8Array([1]) }]; }, put: async () => { calls.push("put"); }, delete: async () => { calls.push("delete"); } };
  const program = { readWindowConfigPacks: async () => [], loadWindowConfigPack: async () => { calls.push("load"); } };
  const configs = createKeptWindowConfigsV1(shelf, { get: () => null });
  const running = configs.restore(program, 1, "doc", () => current);
  await Promise.resolve(); current = false; release();
  await running;
  expect(calls).toEqual([]);
});

test("a cancelled owner between config loads does not load or rewrite the rest", async () => {
  const { createKeptWindowConfigsV1 } = await import("../../../💾️kept-view/🪟️window-configs/🟦️.ts");
  let current = true;
  const calls: string[] = [];
  const entries = ["a", "b"].map(id => ({ window_id: id, window_kind_id: id, envelope_pack: new Uint8Array([1]) }));
  const shelf = { get: async () => entries, put: async () => { calls.push("put"); }, delete: async () => { calls.push("delete"); } };
  const program = { readWindowConfigPacks: async () => [], loadWindowConfigPack: async (_: number, entry: { window_id: string }) => { calls.push(entry.window_id); current = false; } };
  const configs = createKeptWindowConfigsV1(shelf, { get: () => null });
  await configs.restore(program, 1, "doc", () => current);
  expect(calls).toEqual(["a"]);
});

test("retirement during the asynchronous bind releases the exact candidate", async () => {
  const { DocumentAttachmentLaneV1, replaceAttachedDocumentV1 } = await import("../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
  const { admitPreparedDocumentPortV1 } = await import("../../🔒️identity-document-ports/📎️hub-port-and-document-backbone/🧷️port-admission/🟦️.ts");
  let current = true, resume!: () => void, entered!: () => void;
  const waiting = new Promise<void>(resolve => { resume = resolve; });
  const binding = new Promise<void>(resolve => { entered = resolve; });
  const calls: string[] = [], port = {};
  const lane = new DocumentAttachmentLaneV1(async () => {});
  const witness = { bytes: Uint8Array.of(1), documentId: "d", instanceId: 1, plugin: {}, current: () => current };
  const lifecycle = async (choose?: (native: () => Promise<void>) => Promise<void>) => {
    await replaceAttachedDocumentV1(lane, "owner", () => current, {
      retired: undefined, load: async () => { if (choose) await choose(async () => { calls.push("native"); }); },
      bind: async () => { await admitPreparedDocumentPortV1(() => current, async prepared => { prepared(port); entered(); await waiting; }, () => { calls.push("install"); }, async () => { calls.push("retire"); }, () => { calls.push("ready"); }); },
    });
    return current;
  };
  const result = loadKeptReadbackV1(witness, witness, lifecycle, async () => { calls.push("identity"); }, async () => { calls.push("verify"); return true; }, () => { current = false; });
  await binding; current = false; resume();
  expect(await result).toBe(false);
  expect(calls).toEqual(["identity", "install", "retire"]);
});

test("a changed archive replaced during native fallback never binds or verifies", async () => {
  const { DocumentAttachmentLaneV1, replaceAttachedDocumentV1 } = await import("../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
  let current = true, resume!: () => void, entered!: () => void;
  const waiting = new Promise<void>(resolve => { resume = resolve; });
  const loading = new Promise<void>(resolve => { entered = resolve; });
  const calls: string[] = [];
  const lane = new DocumentAttachmentLaneV1(async () => {});
  const witness = { bytes: Uint8Array.of(1), documentId: "d", instanceId: 1, plugin: {}, current: () => current };
  const incoming = { ...witness, bytes: Uint8Array.of(2) };
  const lifecycle = async (choose?: (native: () => Promise<void>) => Promise<void>) => {
    await replaceAttachedDocumentV1(lane, "owner", () => current, {
      retired: undefined, load: async () => { if (choose) await choose(async () => { calls.push("native"); entered(); await waiting; }); },
      bind: async () => { calls.push("bind"); },
    });
    return current;
  };
  const result = loadKeptReadbackV1(witness, incoming, lifecycle, async () => { calls.push("identity"); }, async () => { calls.push("verify"); return true; }, () => { current = false; });
  await loading; current = false; resume();
  expect(await result).toBe(false);
  expect(calls).toEqual(["native"]);
});

test("an edit already admitted before read-back takes the existing merge route", async () => {
  const { FolderArchivePersistenceV1, FolderReadBackRouteV1 } = await import("../../🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts");
  const calls: string[] = [];
  const persistence = new FolderArchivePersistenceV1(async () => { calls.push("save"); });
  persistence.suspend();
  await persistence.published(true);
  const route = new FolderReadBackRouteV1<Uint8Array>(persistence);
  const outcome = await route.archive(Uint8Array.of(1), () => true, {
    load: async () => { calls.push("load"); return true; },
    merge: async () => { calls.push("merge"); return { kind: "merged", merged: 0, ahead: 0 }; },
    history: async () => { calls.push("history"); }, refresh: async () => { calls.push("refresh"); },
    cancelled: () => false, detach: async () => { calls.push("detach"); },
  });
  expect(outcome).toBe("held");
  expect(calls).toContain("merge");
  expect(calls).not.toContain("load");
  expect(persistence.writable).toBe(true);
});

test("retirement during whole verification never commits the provisional port", async () => {
  const { createDocumentPortLeaseV1 } = await import("../../🔒️identity-document-ports/📎️hub-port-and-document-backbone/🧷️port-admission/🟦️.ts");
  let current = true, resume!: () => void, entered!: () => void;
  const waiting = new Promise<void>(resolve => { resume = resolve; });
  const verifying = new Promise<void>(resolve => { entered = resolve; });
  const calls: string[] = [];
  const witness = { bytes: Uint8Array.of(1), documentId: "d", instanceId: 1, plugin: {}, current: () => current };
  const port = createDocumentPortLeaseV1(() => current, () => { calls.push("commit"); }, async () => { calls.push("retire"); });
  const running = (async () => {
    let committed = false;
    try {
      const loaded = await loadKeptReadbackV1(witness, witness, async choose => {
        if (choose) await choose(async () => { calls.push("native"); });
        calls.push("bind");
        return true;
      }, async () => { calls.push("identity"); }, async () => { entered(); await waiting; return true; }, () => {});
      if (!loaded || !current || !port.commit()) return false;
      committed = true; return true;
    } finally { if (!committed) await port.retire(); }
  })();
  await verifying; current = false; resume();
  expect(await running).toBe(false);
  expect(calls).toEqual(["identity", "bind", "retire"]);
});
