import { describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";
import { encodeHostCancel, decodeHostCancel, decodeHostProgress } from "../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/📨️host-receipt/🟦️.ts";
import { TYPED_OPERATION_LANE_HOST_CANCEL } from "../../../../../../../../../🔨️modules/🎭️actor/🖼️wire-turn/🔖️turn-result/🟦️.ts";
import { WgpuOperationDocumentLoads, wgpuCancellationAdmissions } from "./🟦️.ts";
import { WgpuTypedOperationDrive } from "../🧾️typed-operations-and-handle/🟦️.ts";
const token = { receiver: 7, operation: 9007199254740993n, generation: 3n, sequence: 4, attempt: 1 };
function page(payload: Uint8Array) { const header = Buffer.alloc(30); header.writeUInt32LE(7, 0); header.writeBigUInt64LE(44n, 4); header.writeBigUInt64LE(5n, 12); header[24] = 1; header[25] = TYPED_OPERATION_LANE_HOST_CANCEL; header.writeUInt32LE(payload.length, 26); return { tag: "send-message", val: { target: { tag: "shell", val: "7" }, payload: Array.from(Buffer.concat([Buffer.from("semio.typed-operation-page.v1\0"), header, payload])) } }; }
describe("WGPU host cancellation custody", () => {
  test("acks only admitted cancellation and preserves exact pre-load identity", async () => {
    const loads = new WgpuOperationDocumentLoads(), bytes = encodeHostCancel(token), drive = new WgpuTypedOperationDrive(7);
    const turn = { effects: [page(bytes)], uiPatches: [], nextWake: null } as never;
    await drive.observe([turn]); expect(drive.takeAcknowledgements()).toHaveLength(0);
    wgpuCancellationAdmissions.set(7, payload => { const t = decodeHostCancel(payload); return !!t && loads.admitCancellation(t.receiver, String(t.operation), String(t.generation), t.sequence, t.attempt); });
    try {
      const retry = new WgpuTypedOperationDrive(7); await retry.observe([turn]); expect(retry.takeAcknowledgements()).toHaveLength(1);
      let aborted = false; await loads.start(7, String(token.operation), String(token.generation), async signal => { aborted = signal.aborted; }, token.sequence + 1, token.attempt); expect(aborted).toBe(false);
      await loads.start(7, String(token.operation), String(token.generation), async signal => { aborted = signal.aborted; }, token.sequence, token.attempt); expect(aborted).toBe(true);
    } finally { wgpuCancellationAdmissions.delete(7); loads.retire(7); }
  });
});

test("bridge preserves exact cancelled identity into the archive door", async () => {
  const { pluginHandleForBridge } = await import("../🟦️.ts");
  const adopted: unknown[][] = [];
  const handle = { pluginId: "fixture", createApp: async () => 7, destroyApp: async () => {}, adoptHostDocumentEffect: (...args: unknown[]) => adopted.push(args), loadAppDocumentArchive: async () => { throw new Error("should not load"); }, acknowledgeHostDocumentOutcome: async () => true, takeAttributedDocumentEffect: () => ({ pack: Uint8Array.of(1), spr: Uint8Array.of(2), origin: { ...token, operation: String(token.operation), generation: String(token.generation) } }) };
  const bridge = pluginHandleForBridge(handle as never); await bridge.createApp("a");
  try {
    expect(wgpuCancellationAdmissions.get(7)!(encodeHostCancel(token))).toBe(true);
    await expect(bridge.loadAppDocumentArchive(7, new Uint8Array(), String(token.operation), String(token.generation), token.sequence, token.attempt)).rejects.toThrow();
    expect(adopted).toHaveLength(2);
    expect(bridge.takeAttributedDocumentEffect(7)?.origin.operation).toBe(String(token.operation));
  } finally { await bridge.destroyApp(7); }
});

test("late cancellation for each terminal outcome does not reserve a new pending slot", () => {
  for (const _outcome of ["ready", "cancelled", "fault", "superseded"]) {
    const loads = new WgpuOperationDocumentLoads(1);
    loads.markTerminal(7, String(token.operation), String(token.generation), token.sequence, token.attempt);
    expect(loads.admitCancellation(7, String(token.operation), String(token.generation), token.sequence, token.attempt)).toBe(true);
    expect(loads.admitCancellation(7, String(token.operation), String(token.generation), token.sequence + 1, token.attempt)).toBe(true);
    loads.retire(7);
  }
});

test("archive progress forwards exact token without awaiting delivery", async () => {
  const { pluginHandleForBridge } = await import("../🟦️.ts"), seen: unknown[] = [];
  const handle = { pluginId: "fixture", createApp: async () => 8, destroyApp: async () => {}, adoptHostDocumentEffect() {}, loadAppDocumentArchive: async (_id: number, _archive: Uint8Array, _signal: AbortSignal, progress: (status: { completed: number }) => void) => { progress({ completed: 12 }); progress({ completed: 19 }); }, notifyHostDocumentProgress: (_id: number, bytes: Uint8Array) => { seen.push(decodeHostProgress(bytes)); return new Promise(() => {}); } };
  const bridge = pluginHandleForBridge(handle as never); await bridge.createApp("a");
  try { await bridge.loadAppDocumentArchive(8, new Uint8Array(), String(token.operation), String(token.generation), token.sequence, token.attempt); expect(seen).toEqual([{ token: { ...token, receiver: 8 }, completed: 12n }, { token: { ...token, receiver: 8 }, completed: 19n }]); }
  finally { await bridge.destroyApp(8); }
});

test("archive door refuses partial effect identity without inventing a token", async () => {
  const { pluginHandleForBridge } = await import("../🟦️.ts");
  let loads = 0, adoptions = 0;
  const handle = { pluginId: "fixture", createApp: async () => 11, destroyApp: async () => {}, adoptHostDocumentEffect: () => { adoptions++; }, loadAppDocumentArchive: async () => { loads++; } };
  const bridge = pluginHandleForBridge(handle as never); await bridge.createApp("a");
  try {
    await expect(bridge.loadAppDocumentArchive(11, new Uint8Array(), String(token.operation), String(token.generation))).rejects.toThrow("wgpu-document-load.identity");
    await expect(bridge.loadAppDocumentArchive(11, new Uint8Array(), String(token.operation), String(token.generation), token.sequence)).rejects.toThrow("wgpu-document-load.identity");
    expect(loads).toBe(0); expect(adoptions).toBe(0);
    await bridge.loadAppDocumentArchive(11, new Uint8Array());
    expect(loads).toBe(1); expect(adoptions).toBe(0);
  } finally { await bridge.destroyApp(11); }
});
