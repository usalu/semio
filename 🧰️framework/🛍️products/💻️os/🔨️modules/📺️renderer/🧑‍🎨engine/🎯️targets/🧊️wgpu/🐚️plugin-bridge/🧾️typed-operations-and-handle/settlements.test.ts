import { describe, expect, it } from "vitest";
import fixture from "../../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🧾️settlements/🔣️fixture.json";
import { observeWgpuSettlements, takeWgpuSettlements, WgpuTypedOperationDrive } from "./🟦️.ts";

describe("wgpu terminal settlements", () => {
  it("projects the shared owner and terminal witness corpus exactly once", async () => {
    const owner = fixture[0]!.receiver;
    for (const row of fixture) await observeWgpuSettlements(owner, [{ token: { receiver: row.receiver, operation: BigInt(row.operation), generation: BigInt(row.generation), sequence: row.sequence, attempt: row.attempt }, lane: row.lane, payload: new TextEncoder().encode(row.body) }]);
    const settled = takeWgpuSettlements(owner).receipts;
    expect(settled.map(row => row.status)).toEqual(fixture.filter(row => row.receiver === owner).map(row => row.status));
    expect(settled.map(row => row.operation)).toEqual(fixture.filter(row => row.receiver === owner).map(row => String(row.operation)));
    expect(takeWgpuSettlements(owner)).toEqual({ receipts: [], overflow: false });
    expect(takeWgpuSettlements(fixture.at(-1)!.receiver)).toEqual({ receipts: [], overflow: false });
  });
  it("forwards scanner pages and rejects duplicate witness members", async () => {
    const owner = 901, body = new TextEncoder().encode('{"version":1,"kind":"terminal","operationId":"8","generation":"22","outcome":"fault","outcome":"complete"}');
    const magic = new TextEncoder().encode("semio.typed-operation-page.v1\0"), bytes = new Uint8Array(magic.length + 30 + body.length), header = new DataView(bytes.buffer, magic.length, 30);
    bytes.set(magic); header.setUint32(0, owner, true); header.setBigUint64(4, 8n, true); header.setBigUint64(12, 22n, true); header.setUint32(20, 7, true); header.setUint8(25, 10); header.setUint32(26, body.length, true); bytes.set(body, magic.length + 30);
    const turn = { effects: [{ tag: "send-message", val: { target: { tag: "shell", val: String(owner) }, payload: Array.from(bytes) } }], uiPatches: [], nextWake: null } as never;
    const drive = new WgpuTypedOperationDrive(owner); await drive.observe([turn]);
    expect(drive.takeAcknowledgements()).toHaveLength(1);
    expect(takeWgpuSettlements(owner).receipts).toMatchObject([{ operation: "8", generation: "22", sequence: 7, status: "unconfirmed" }]);
  });
  it("preserves large token identities through the browser bridge", async () => {
    const { pluginHandleForBridge } = await import("../🟦️.ts");
    const row = { operation: "9007199254740993", generation: "9007199254740995", sequence: 4, attempt: 1, status: "cancelled" };
    const bridge = pluginHandleForBridge({ takeOperationSettlements: (instance: number) => ({ receipts: instance === 7 ? [row] : [], overflow: false }) } as never);
    expect(JSON.parse(bridge.takeOperationSettlements(7))).toEqual({ receipts: [row], overflow: false });
    expect(JSON.parse(bridge.takeOperationSettlements(8))).toEqual({ receipts: [], overflow: false });
  });
  it("keeps reused operation IDs in distinct generations", async () => {
    const token = { receiver: 902, operation: 7n, generation: 1n, sequence: 0, attempt: 0 }, payload = new TextEncoder().encode("typed-operation-complete");
    await observeWgpuSettlements(902, [{ token, lane: 10, payload }, { token: { ...token, generation: 2n }, lane: 10, payload }]);
    expect(takeWgpuSettlements(902).receipts.map(({ operation, generation }) => [operation, generation])).toEqual([["7", "1"], ["7", "2"]]);
  });
  it("reports overflow instead of silently confirming missing terminal pages", async () => {
    const payload = new TextEncoder().encode("typed-operation-complete");
    for (let operation = 0; operation < 65; operation++) await observeWgpuSettlements(903, [{ token: { receiver: 903, operation: BigInt(operation), generation: 1n, sequence: 0, attempt: 0 }, lane: 10, payload }]);
    const batch = takeWgpuSettlements(903);
    expect(batch.overflow).toBe(true);
    expect(batch.receipts).toHaveLength(1);
    expect(takeWgpuSettlements(903).overflow).toBe(false);
  });
});
