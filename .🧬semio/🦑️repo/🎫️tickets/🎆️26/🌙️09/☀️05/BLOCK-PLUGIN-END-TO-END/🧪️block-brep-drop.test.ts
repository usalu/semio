import { strict as assert } from "node:assert";
import { test } from "bun:test";
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import {
  acceptsDroppedFileV1, fileDropPortV1, hasDroppedPickV1, importDroppedFilesV1, takeDroppedPickV1, withDroppedPickV1,
} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts";
import law from "./🧪️block-brep-drop.json";

const file = new File([new Uint8Array([83, 66, 82, 80])], law.file, { type: law.mediaType });
const app = {
  controllerId: "block3d",
  commands: [
    { id: "importSnapshot", args: [{ id: "fileDrop", schema: { options: [{ value: ".glb" }] } }, { id: "fileDropBytes", schema: { max: 4096 } }] },
    { id: law.action, args: [
      { id: "fileDrop", schema: { options: [{ value: ".sbrep" }] } },
      { id: "fileDropBytes", schema: { max: law.maximumBytes } },
      { id: "fileDropPick", schema: {} },
    ] },
  ],
} as Parameters<typeof fileDropPortV1>[0];

test("declared BRep drop takes the picker route while a GLB stays on mesh import", async () => {
  const routed: string[] = [];
  const normal = new File([new Uint8Array([1])], "Model.glb");
  assert.deepEqual(fileDropPortV1(app, file), { action: law.action, accept: [".sbrep"], maximumBytes: law.maximumBytes, picked: true });
  assert.equal(acceptsDroppedFileV1([".sbrep"], file), true);
  await importDroppedFilesV1(app!, "world", [file, normal], {
    dispatch: async ({ action }) => routed.push(action),
    open: async () => assert.fail("dropped file opened a different application"),
    refuse: () => assert.fail("valid file was refused"),
    report: () => assert.fail("drop set was inferred"),
  });
  assert.deepEqual(routed, [law.action, "importSnapshot"]);
});

test("dropped picker data is consumed once and belongs to the exact action and program instance", async () => {
  assert.equal(hasDroppedPickV1(law.owner), false);
  await withDroppedPickV1(law.owner, file, async () => {
    assert.equal(hasDroppedPickV1(law.owner), true);
    assert.equal(takeDroppedPickV1(law.otherAction), undefined);
    assert.equal(takeDroppedPickV1(law.otherPlugin), undefined);
    assert.equal(takeDroppedPickV1(law.owner), file);
    assert.equal(takeDroppedPickV1(law.owner), null);
  });
  assert.equal(takeDroppedPickV1(law.owner), undefined);
  await assert.rejects(withDroppedPickV1(law.owner, file, async () => { throw new Error("cancel"); }), /cancel/);
  assert.equal(takeDroppedPickV1(law.owner), undefined);
});

test("Chromium desktop drop transfers its native bytes through the retained picker sink", async () => {
  const bundle = await Bun.build({
    target: "browser", format: "esm",
    entrypoints: [fileURLToPath(new URL("./🧪️block-brep-drop-browser.ts", import.meta.url))],
  });
  assert.ok(bundle.success, JSON.stringify(bundle.logs));
  const module = await bundle.outputs[0]!.text();
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage();
    await page.setContent('<section data-slot="window"><canvas></canvas></section>');
    const observed = await page.evaluate(async ({ module, app, law }) => {
      const url = URL.createObjectURL(new Blob([module], { type: "text/javascript" }));
      const { DROPPED_FILE_ARG, importDroppedFilesV1, installNaturalFileDropV1, pickOriginalMedia, takeDroppedPickV1, takePastedMediaV1, withDroppedPickV1 } = await import(url);
      const loan = { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: law.owner.instanceId, documentId: "block", baseRevision: "4".repeat(64) };
      const bytes = [83, 66, 82, 80, 1, 2, 2];
      const frames: string[] = [];
      let encoded: number[] = [];
      let chooser = false;
      const canvas = document.querySelector("canvas")!;
      const complete = Promise.withResolvers<string>();
      const close = installNaturalFileDropV1(window, async () => { complete.reject(new Error("drop escaped its window")); }, (files: readonly File[]) =>
        importDroppedFilesV1(app, "world", files, {
          open: async () => complete.reject(new Error("file escaped its declared action")),
          refuse: () => complete.reject(new Error("file was refused")),
          report: () => complete.reject(new Error("file was treated as a set")),
          async dispatch({ action, args }: { action: string; args: Record<string, unknown> }) {
            if (action !== law.action) throw new Error("unexpected import action");
            const [file] = takePastedMediaV1(args[DROPPED_FILE_ARG]);
            const status = await withDroppedPickV1(law.owner, file, () => pickOriginalMedia(
              { loan, kind: 1, maximumFileBytes: law.maximumBytes },
              { current: () => true, async cross(frame: { kind: string }, body?: Uint8Array) { frames.push(frame.kind); if (body) encoded.push(...body); } },
              async () => {
                const held = takeDroppedPickV1(law.owner);
                if (!held) { chooser = true; return []; }
                return [held];
              },
              () => true, () => ({ signal: new AbortController().signal, progress() {}, finish() {} }),
            ));
            complete.resolve(status);
          },
        }));
      try {
        const dataTransfer = new DataTransfer();
        dataTransfer.items.add(new File([Uint8Array.from(bytes)], law.file, { type: law.mediaType }));
        const drag = { bubbles: true, cancelable: true, dataTransfer };
        canvas.dispatchEvent(new DragEvent("dragover", drag));
        canvas.dispatchEvent(new DragEvent("drop", drag));
        const status = await complete.promise;
        return { frames, encoded, chooser, status };
      } finally { close(); URL.revokeObjectURL(url); }
    }, { module, app: app!, law });
    assert.deepEqual(observed, { frames: ["begin", "page", "complete"], encoded: [83, 66, 82, 80, 1, 2, 2], chooser: false, status: "complete" });
  } finally { await browser.close(); }
}, 30_000);
