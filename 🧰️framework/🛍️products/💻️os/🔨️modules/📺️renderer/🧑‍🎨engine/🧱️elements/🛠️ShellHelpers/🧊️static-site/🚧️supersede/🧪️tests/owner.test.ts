import { describe, expect, it } from "bun:test";
import { Database } from "bun:sqlite";
import rows from "./owner.json";
import { captureSupersedeTargetV1, deliverSupersedeArchiveV1 } from "../owner.ts";

describe("supersede exact owner", () => {
  it("matches the independent identity oracle", async () => {
    using db = new Database(":memory:");
    for (const row of rows) {
      let identity = { app_instance_id: row.instance, parent_document_id: row.document, base_revision: BigInt(row.revision) };
      const target = await captureSupersedeTargetV1({ name: "Sample", instanceId: row.instance, alive: () => true, identity: async () => identity, atRisk: async () => true, save: async () => "saved" });
      identity = { app_instance_id: row.currentInstance, parent_document_id: row.currentDocument, base_revision: BigInt(row.currentRevision) };
      const oracle = db.query("select ?1 = ?2 and ?3 = ?4 and ?5 = ?6 as same").get(row.instance, row.currentInstance, row.document, row.currentDocument, row.revision, row.currentRevision) as { same: number };
      expect(Boolean(oracle.same)).toBe(row.expected);
      expect(await target.current()).toBe(row.expected);
    }
  });

  it("refuses missing, foreign, retired or changing owner identity", async () => {
    const identity = { app_instance_id: 7, parent_document_id: "a", base_revision: 3n };
    const base = { name: null, instanceId: 7, alive: () => true, identity: async () => identity, atRisk: async () => true, save: async () => "saved" as const };
    await expect(captureSupersedeTargetV1({ ...base, identity: async () => ({ ...identity, parent_document_id: null }) })).rejects.toThrow();
    await expect(captureSupersedeTargetV1({ ...base, identity: async () => ({ ...identity, app_instance_id: 8 }) })).rejects.toThrow();
    let alive = true;
    await expect(captureSupersedeTargetV1({ ...base, alive: () => alive, identity: async () => { alive = false; return identity; } })).rejects.toThrow();
  });

  it("retains captured identity values even if the source reuses a mutable object", async () => {
    const identity = { app_instance_id: 7, parent_document_id: "a", base_revision: 3n };
    const target = await captureSupersedeTargetV1({ name: null, instanceId: 7, alive: () => true, identity: async () => identity, atRisk: async () => true, save: async () => "saved" });
    identity.base_revision = 4n;
    expect(await target.current()).toBe(false);
  });

  it("passes exact current and live checks to the saved archive owner", async () => {
    let alive = true, delivered = 0, capturedRevision: bigint | null = null;
    const target = await captureSupersedeTargetV1({ name: null, instanceId: 7, alive: () => alive, identity: async () => ({ app_instance_id: 7, parent_document_id: "a", base_revision: 3n }), atRisk: async () => true, save: async (current, active, revision) => { capturedRevision = revision; await deliverSupersedeArchiveV1(current, active, new AbortController().signal, () => { delivered++; }); return "saved"; } });
    expect(await target.save()).toBe("saved");
    expect(delivered).toBe(1);
    expect(capturedRevision).toBe(3n);
    alive = false;
    await expect(target.save()).rejects.toThrow();
    expect(delivered).toBe(1);
  });

  it("does not deliver after cancellation or owner loss during a pending identity read", async () => {
    for (const mode of ["abort", "retire", "changed"]) {
      const controller = new AbortController(); let alive = true, delivered = 0;
      let resolve!: (value: boolean) => void;
      const pending = deliverSupersedeArchiveV1(() => new Promise<boolean>(done => { resolve = done; }), () => alive, controller.signal, () => { delivered++; });
      if (mode === "abort") controller.abort();
      if (mode === "retire") alive = false;
      resolve(mode !== "changed");
      await expect(pending).rejects.toThrow();
      expect(delivered).toBe(0);
    }
  });

  it("retains the request signal through a pending save even when the export task stays active", async () => {
    const request = new AbortController(), task = new AbortController(); let delivered = 0;
    let resume!: () => void, started!: () => void;
    const wait = new Promise<void>(done => { resume = done; });
    const entered = new Promise<void>(done => { started = done; });
    const target = await captureSupersedeTargetV1({ name: null, instanceId: 7, alive: () => true, identity: async () => ({ app_instance_id: 7, parent_document_id: "a", base_revision: 3n }), atRisk: async () => true, save: async (current, alive) => { started(); await wait; await deliverSupersedeArchiveV1(current, alive, task.signal, () => { delivered++; }); return "saved"; } });
    const result = target.save(request.signal);
    await entered;
    request.abort(); resume();
    await expect(result).rejects.toThrow();
    expect(task.signal.aborted).toBe(false);
    expect(delivered).toBe(0);
  });
});
