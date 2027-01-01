import { expect, test } from "bun:test";
import { NodeIO } from "@gltf-transform/core";
import { normalizedOriginalModelV1 } from "../../../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { pickOriginalMedia } from "../../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { requestedMeshPreviewV1 } from "../📎️mesh-preview.ts";
import fixture from "./original-model-preview.cases.json";

const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 1, documentId: "doc", baseRevision: "0".repeat(64) };

for (const law of fixture.transfers) test(law.name, async () => {
  const events: string[] = [];
  const task = new AbortController();
  const original = new File([fixture.obj], fixture.file, { type: "model/obj" });
  let offered: File | undefined;
  let normalized: File | undefined;
  const preview = requestedMeshPreviewV1(file => {
    offered = file;
    events.push("preview");
    if (law.abort) task.abort();
    return () => { events.push("retire"); };
  }, () => true);
  try {
    await expect(pickOriginalMedia(
      { loan, kind: 1, maximumFileBytes: 8192 },
      {
        current: () => true,
        async cross(frame) { if (frame.kind === "complete" || frame.kind === "cancel") events.push(frame.kind); },
      },
      async () => [original], () => true,
      () => ({ signal: task.signal, progress() {}, finish: () => { events.push("finish"); } }),
      {
        async source(file, control) {
          normalized = await normalizedOriginalModelV1(file, 8192, {
            signal: control.signal, progress: control.progress,
            preview: asset => preview.offer(asset, control.signal),
          });
          return normalized;
        },
        submit() { events.push("submit"); },
      },
    )).resolves.toBe(law.abort ? "cancelled" : "complete");
  } finally {
    preview.retire();
  }
  expect(events).toEqual(law.events);
  expect(offered).toBe(normalized);
  expect(offered?.type).toBe("model/gltf-binary");
  const document = await new NodeIO().readBinary(new Uint8Array(await offered!.arrayBuffer()));
  const position = document.getRoot().listMeshes()[0]!.listPrimitives()[0]!.getAttribute("POSITION");
  expect(Array.from(position!.getArray()!)).toEqual(fixture.positions);
});

test("stale owners cannot offer a preview and retiring twice is harmless", () => {
  let current = false;
  const file = new File([], "part.glb");
  const signals = new AbortController();
  const calls: string[] = [];
  const preview = requestedMeshPreviewV1(() => {
    calls.push("preview");
    return () => { calls.push("retire"); };
  }, () => current);
  expect(preview.offer(file, signals.signal)).toBe(false);
  current = true;
  expect(preview.offer(file, signals.signal)).toBe(true);
  expect(preview.offer(file, signals.signal)).toBe(false);
  preview.retire();
  signals.abort();
  preview.offer(file, new AbortController().signal);
  expect(calls).toEqual(["preview", "retire"]);
});


test("owner retirement during preview publication rejects and clears that publication", () => {
  let current = true, clears = 0;
  const preview = requestedMeshPreviewV1(() => { current = false; return () => { clears++; }; }, () => current);
  expect(preview.offer(new File([], "part.glb"), new AbortController().signal)).toBe(false);
  expect(clears).toBe(1);
  current = true;
  expect(preview.offer(new File([], "next.glb"), new AbortController().signal)).toBe(false);
  preview.retire();
  expect(clears).toBe(1);
});
