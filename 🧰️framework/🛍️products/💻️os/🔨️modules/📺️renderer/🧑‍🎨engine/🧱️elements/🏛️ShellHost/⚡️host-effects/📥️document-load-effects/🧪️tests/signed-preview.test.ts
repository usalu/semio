import { expect, test } from "bun:test";
import { captureFilePreviewWindowV1, createWindowMountRegistryV1 } from "../../../⌨️window-scope/mount.ts";
import { NodeIO } from "@gltf-transform/core";
import { writeGlbBlob } from "../../../../../../../../../../🔨️modules/🧊️3d/🗿️model/glb-blob.ts";
import { ACTOR_BYTE_PAGE_BYTES } from "@semio-tech/framework/actor/page";
import { parseBrowserActorActionResultV1 } from "@semio-tech/framework/browser-bundle/action-handoff";
import { SignedOriginalMediaOwner } from "../../../../../../../🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/🟦️.ts";
import { SignedOriginalMediaTransfer } from "../../../../../../../🏪️store/👷️worker/🧷️actor-reservation/📥️original-media/crossing.ts";
import actions from "../../../../../../../🔌️plugin/🌐️browser-bundle/🎯️action-handoff/🧪️tests/🧫️fixtures/🔣️.json";
import { normalizedOriginalModelV1 } from "../../../../🛠️ShellHelpers/🧊️model-file/🟦️.ts";
import { pickOriginalMedia } from "../../../../🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { createSignedOriginalMediaExchange } from "../../../../🔌️PluginRuntime/🚚️handle-turn-drive/signed-original-media-exchange.ts";
import { requestedMeshPreviewV1, signedOriginalMeshPreviewV1 } from "../📎️mesh-preview.ts";
import model from "./original-model-preview.cases.json";
import cases from "./signed-preview.cases.json";

const loan = { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0 as const, documentId: "doc", baseRevision: "0".repeat(64) };

for (const law of cases) test(law.name, async () => {
  const events: string[] = [];
  const previewOffers: boolean[] = [];
  let previewPages = 0;
  const progress: Array<[number, number | null]> = [];
  const task = new AbortController();
  const pausedPreview = Promise.withResolvers<boolean>();
  let previewTimer: ReturnType<typeof setTimeout> | undefined;
  const io = new NodeIO();
  const file = new File([model.obj], model.file, { type: "model/obj" });
  const normalized = await normalizedOriginalModelV1(file, 8192, { signal: task.signal, progress() {} });
  const geometry = await io.readBinary(new Uint8Array(await normalized.arrayBuffer()));
  geometry.getRoot().setExtras({ padding: "x".repeat(ACTOR_BYTE_PAGE_BYTES) });
  const authored = await io.writeBinary(geometry);
  let glb = authored;
  if (law.document !== undefined) {
    const jsonLength = new DataView(authored.buffer, authored.byteOffset).getUint32(12, true);
    const document = JSON.parse(new TextDecoder().decode(authored.subarray(20, 20 + jsonLength)));
    const amended = writeGlbBlob({ ...document, ...law.document }, [authored.subarray(28 + jsonLength)]);
    glb = new Uint8Array(await amended.arrayBuffer());
  }
  expect(glb.length).toBeGreaterThan(ACTOR_BYTE_PAGE_BYTES);
  const pages = Array.from({ length: Math.ceil(glb.length / ACTOR_BYTE_PAGE_BYTES) }, (_, index) => {
    const offset = index * ACTOR_BYTE_PAGE_BYTES;
    return { extent: glb.length, offset, bytes: Array.from(glb.subarray(offset, offset + ACTOR_BYTE_PAGE_BYTES)) };
  });
  if (law.mode === "out-of-order") pages.reverse();
  let current = true;
  let received: File | undefined;
  const windows = createWindowMountRegistryV1();
  windows.reconcile(new Set(["preview"]));
  const previewWindow = captureFilePreviewWindowV1(windows, "preview", null)!;
  const mesh = requestedMeshPreviewV1(offered => previewWindow.retain(() => {
    if (law.mode === "show-failed") { events.push("preview-failed"); throw new Error("renderer unavailable"); }
    received = offered;
    events.push("preview");
    if (law.mode === "cancel") queueMicrotask(() => task.abort());
    return () => { events.push("retire"); };
  }), () => current);
  const preview = signedOriginalMeshPreviewV1(mesh.offer, () => current);
  const issued = { loan, kind: 1, maximumFileBytes: 8192 };
  const child = {};
  const transfer = new SignedOriginalMediaTransfer(new SignedOriginalMediaOwner(loan.documentId,
    () => ({ child, bindingGeneration: 1n, closed: false })));
  transfer.register(issued, 2);
  const exchange = createSignedOriginalMediaExchange(issued, {
    current: () => current,
    active: () => true,
    preview(page, signal) {
      if (law.mode === "receiver-stalled") {
        events.push("preview-wait");
        queueMicrotask(() => task.abort());
        previewTimer = setTimeout(() => {
          events.push("preview-fallback");
          pausedPreview.resolve(false);
        }, 500);
        return pausedPreview.promise;
      }
      if (law.mode === "receiver-failed") {
        events.push("preview-failed");
        return Promise.reject(new Error("preview unavailable"));
      }
      if (law.mode === "closed-preview-window") windows.reconcile(new Set());
      const offered = preview.offer(page, signal);
      if (law.mode === "retire-during-validation" && page.offset + page.bytes.length === page.extent) preview.retire();
      return offered;
    },
    async dispatch(input) {
      const phase = input.frame.phase;
      if (input.frame.phase === "complete") previewOffers.push(input.frame.preview === true);
      else expect(input.frame).not.toHaveProperty("preview");
      const transferred = await transfer.advance(input, async (crossing, observe) => {
        expect(crossing).toBeDefined();
        if (phase === "page") expect(crossing?.page?.bytes).toEqual(new Uint8Array(await file.arrayBuffer()));
        const previewPage = input.frame.phase === "complete" && input.frame.preview === true ? pages.shift() : undefined;
        if (previewPage) ++previewPages;
        if (law.mode === "stale-owner" && previewPage) current = false;
        if (phase === "cancel") events.push("cancel");
        observe({ kind: 0, originalMediaAck: {
          loan, phase, owner: 0n, seq: 2n, kind: issued.kind, extent: file.size,
          pageIndex: input.frame.phase === "page" ? input.frame.index : null,
          result: previewPage ? "pending" : "accepted",
          preview: previewPage && { ...previewPage, bytes: Uint8Array.from(previewPage.bytes) },
          commit: phase === "complete" && !previewPage ? { operation: 1n, revision: 2n } : null,
        } });
      });
      return parseBrowserActorActionResultV1({
        ...actions.acknowledged, mutationCount: 0, commit: transferred.commit, originalMediaReceipt: transferred.receipt,
      });
    },
    async publish(result) { if (result.commit) events.push("commit"); return "applied"; },
  });
  const pickerExchange = law.mode === "missing-preview-owner" ? {
    ...exchange,
    cross: (frame: Parameters<typeof exchange.cross>[0], bytes: Parameters<typeof exchange.cross>[1], owned: () => boolean) =>
      exchange.cross(frame, bytes, owned),
  } : exchange;
  try {
    await expect(pickOriginalMedia(
      { loan, kind: 1, maximumFileBytes: 8192 }, pickerExchange, async () => [file], () => current,
      () => ({ signal: task.signal, progress: (done, total) => { progress.push([done, total]); }, finish: () => { events.push("finish"); } }),
    )).resolves.toBe(law.mode === "cancel" || law.mode === "stale-owner" || law.mode === "receiver-stalled" ? "cancelled" : "complete");
  } finally {
    clearTimeout(previewTimer);
    preview.retire();
    mesh.retire();
  }
  if (law.mode === "receiver-stalled") {
    pausedPreview.resolve(true);
    await new Promise<void>(resolve => setTimeout(resolve, 0));
    expect(progress.at(-1)).toEqual([0, null]);
  }
  expect(events).toEqual(law.events);
  if (law.previewOffers) expect(previewOffers).toEqual(law.previewOffers);
  if (law.previewPages !== undefined) expect(previewPages).toBe(law.previewPages);
  if (law.mode === "accept") {
    expect(progress.slice(-3)).toEqual([[ACTOR_BYTE_PAGE_BYTES, glb.length], [glb.length, glb.length], [0, null]]);
  }
  if (law.mode === "invalid") {
    expect(progress.slice(-2)).toEqual([[ACTOR_BYTE_PAGE_BYTES, glb.length], [0, null]]);
  }
  if (received) {
    const exact = new Uint8Array(await received.arrayBuffer());
    expect(exact).toEqual(glb);
    const decoded = await io.readBinary(exact);
    const position = decoded.getRoot().listMeshes()[0]!.listPrimitives()[0]!.getAttribute("POSITION");
    expect(Array.from(position!.getArray()!)).toEqual(model.positions);
  }
});
