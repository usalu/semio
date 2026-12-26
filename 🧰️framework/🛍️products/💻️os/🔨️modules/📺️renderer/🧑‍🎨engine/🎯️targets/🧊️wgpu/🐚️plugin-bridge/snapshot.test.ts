import { expect, test } from "vitest";
import { pluginHandleForBridge } from "./🟦️.ts";

const operation = { app_instance_id: 7, parent_document_id: "doc", base_revision: 9007199254740993n, operation_id: 2n, generation: 1n };
const identity = { appInstanceId: 7, parentDocumentId: "doc", baseRevision: "9007199254740993" };

test("the wgpu bridge reads the owned snapshot and cancels an interrupted export", async () => {
  const calls: string[] = [];
  let release!: () => void;
  let entered!: () => void;
  const ready = new Promise<void>(resolve => { entered = resolve; });
  const held = new Promise<void>(resolve => { release = resolve; });
  let waiting = false;
  const handle = {
    pluginId: "fixture", createApp: async () => 7, destroyApp: async () => {},
    readAppDocumentIdentity: async () => identity,
    submitMediaExport: async (_id: number, port: string, document: string, revision: bigint) => { expect([port, document, revision]).toEqual(["semio.snapshot.pack", "doc", operation.base_revision]); calls.push("submit"); return operation; },
    pollMediaExport: async () => { calls.push("poll"); if (waiting) { entered(); await held; } return { handle: operation, state: "complete", applied_progress: 0n, checkpoint_available: false, descriptor: [], mime_type: "application/vnd.semio.pack", total_bytes: 2n, detail: "" }; },
    takeMediaExportChunk: async () => { calls.push("take"); return { handle: operation, data: Uint8Array.of(3, 4), terminal: true }; },
    cancelMediaExport: async (_id: number, actual: typeof operation) => { expect(actual).toEqual(operation); calls.push("cancel"); },
  };
  const bridge = pluginHandleForBridge(handle as never);
  await bridge.createApp("editor");
  expect(await bridge.readSnapshotPack(7, "doc", identity.baseRevision, () => false)).toEqual(Uint8Array.of(3, 4));
  expect(calls).toEqual(["submit", "poll", "take"]);
  calls.length = 0;
  waiting = true;
  const pending = bridge.readSnapshotPack(7, "doc", identity.baseRevision, () => false);
  await ready;
  const retiring = bridge.destroyApp(7);
  release();
  await expect(pending).rejects.toThrow();
  await retiring;
  expect(calls).toEqual(["submit", "poll", "cancel"]);
});
