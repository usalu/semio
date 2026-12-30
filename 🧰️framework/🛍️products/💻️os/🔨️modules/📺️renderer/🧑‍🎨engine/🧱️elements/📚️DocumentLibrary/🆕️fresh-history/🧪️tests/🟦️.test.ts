import { describe, expect, test } from "bun:test";
import { encodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";
import { JSDOM } from "jsdom";
import cases from "./cases.json";
import { decodeFreshHistoryCarrierV1, freshHistoryCopyV1 } from "../🟦️.ts";

const archive = { parent_pack: [1], parent_spr: [], members: [] };
const carrier = () => new TextEncoder().encode("pk:" + btoa(Array.from(encodeDocumentArchiveBytes(archive), b => String.fromCharCode(b)).join("")));

describe("fresh history", () => {
  test("validates the neutral carrier against a browser base64 implementation", () => {
    const { window } = new JSDOM();
    for (const row of cases) {
      if (!row.valid) { expect(() => decodeFreshHistoryCarrierV1(new TextEncoder().encode(row.carrier))).toThrow(); continue; }
      const oracle = Array.from(window.atob(row.carrier.slice(3)), c => c.charCodeAt(0));
      expect(oracle).toEqual(row.bytes);
      expect(Array.from(decodeFreshHistoryCarrierV1(new TextEncoder().encode(row.carrier)))).toEqual(oracle);
    }
    window.close();
  });
  test("copies on a fresh instance and transfers only after durable publication", async () => {
    const log: string[] = [];
    const result = await freshHistoryCopyV1({
      signal: new AbortController().signal, sourceIdentity: "source", sourceCurrent: () => true,
      capture: async () => ({ current: () => true, release: () => { log.push("release"); } }),
      exportFresh: async () => ({ port: "fresh-history", data: carrier() }),
      create: async () => { log.push("create"); return 2; },
      copy: async (_id, value) => { expect(Array.from(value.parent_pack)).toEqual(archive.parent_pack); log.push("copy"); },
      identity: async () => "copy", attach: async () => { log.push("attach"); return "receipt"; },
      publish: async () => { log.push("publish"); }, close: async () => { log.push("close"); },
      destroy: async () => { log.push("destroy"); }, transfer: () => { log.push("transfer"); },
    });
    expect(result).toEqual({ instanceId: 2, identity: "copy", receipt: "receipt" });
    expect(log).toEqual(["create", "copy", "attach", "publish", "transfer", "release"]);
  });
  test("closes and destroys an unpublished copy on cancellation", async () => {
    const controller = new AbortController(); const log: string[] = [];
    await expect(freshHistoryCopyV1({
      signal: controller.signal, sourceIdentity: "source", sourceCurrent: () => true,
      capture: async () => ({ current: () => true, release: () => { log.push("release"); } }),
      exportFresh: async () => ({ port: "fresh-history", data: carrier() }), 
      create: async () => 2, copy: async () => {}, identity: async () => "copy",
      attach: async () => { controller.abort(); return "receipt"; }, publish: async () => { log.push("publish"); },
      close: async () => { log.push("close"); }, destroy: async () => { log.push("destroy"); }, transfer: () => {},
    })).rejects.toThrow();
    expect(log).toEqual(["close", "destroy", "release"]);
  });
  test("rejects a reused identity before attachment and destroys the copy", async () => {
    const log: string[] = [];
    await expect(freshHistoryCopyV1({
      signal: new AbortController().signal, sourceIdentity: "source", sourceCurrent: () => true,
      capture: async () => ({ current: () => true, release: () => { log.push("release"); } }),
      exportFresh: async () => ({ port: "fresh-history", data: carrier() }),
      create: async () => 2, copy: async () => {}, identity: async () => "source",
      attach: async () => { log.push("attach"); return 1; }, publish: async () => {}, close: async () => {},
      destroy: async () => { log.push("destroy"); }, transfer: () => {},
    })).rejects.toThrow("fresh-history.identity-invalid");
    expect(log).toEqual(["destroy", "release"]);
  });
  test("rejects a stale source before creating a copy", async () => {
    const log: string[] = []; let fresh = true;
    await expect(freshHistoryCopyV1({
      signal: new AbortController().signal, sourceIdentity: "source", sourceCurrent: () => fresh,
      capture: async () => ({ current: () => true, release: () => { log.push("release"); } }),
      exportFresh: async () => { fresh = false; return { port: "fresh-history", data: carrier() }; },
      create: async () => { log.push("create"); return 2; }, copy: async () => {}, identity: async () => "copy",
      attach: async () => 1, publish: async () => {}, close: async () => {}, destroy: async () => {}, transfer: () => {},
    })).rejects.toThrow("fresh-history.source-retired");
    expect(log).toEqual(["release"]);
  });
});
