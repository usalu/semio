import { strict as assert } from "node:assert";
import { test } from "bun:test";
import _ from "lodash";
import { chromium } from "playwright";
import { fileURLToPath } from "node:url";
import fixture from "./🧪️original-picker-feedback.json";
import { originalMediaFailureNoticeV1, pickOriginalMedia } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts";
import { documentTransferNoticeTextV1, documentTransferProgressTextV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts";

const loan = { operationId: "1".repeat(16), generation: "2".repeat(16), instanceId: 3, documentId: "block", baseRevision: "4".repeat(64) };

for (const law of fixture.cases) test(law.id, async () => {
  const name = "Model.sbrep";
  const file = new File([new Uint8Array(law.bytes)], name);
  const control = new AbortController();
  const frames: string[] = [];
  const progress: Array<[number, number | null]> = [];
  const selected = law.truncate ? { name, size: file.size, type: file.type, slice: () => new Blob([]) } : file;
  let finished = 0;
  let observedProcessing = false;
  const result: { status?: "complete" | "cancelled"; reason?: unknown; notice?: ReturnType<typeof originalMediaFailureNoticeV1> } = await pickOriginalMedia({ loan, kind: 1, maximumFileBytes: law.limit }, {
    current: () => true,
    async cross(frame, bytes, _current, signal) {
      frames.push(frame.kind);
      if (frame.kind === "page") assert.deepEqual(bytes, new Uint8Array(await file.arrayBuffer()));
      if (frame.kind !== "complete") return;
      observedProcessing = _.isEqual(progress.at(-1), [0, null]) && finished === 0;
      if (law.id === "refused") throw new Error("original-media.refused");
      if (law.id === "cancel") {
        assert.equal(signal, control.signal);
        control.abort();
        signal?.throwIfAborted();
      }
    },
  }, async () => [selected], () => true, () => ({
    signal: control.signal,
    progress: (done, total) => progress.push([done, total]),
    finish() { finished++; },
  })).then(status => ({ status }), error => ({
    reason: error.reason, notice: originalMediaFailureNoticeV1(error),
  }));
  assert.ok(_.isEqual(frames, law.frames), JSON.stringify(frames));
  assert.ok(_.isEqual(progress, law.progress), JSON.stringify(progress));
  assert.equal(finished, 1);
  assert.equal(observedProcessing, law.frames.includes("complete"));
  if (observedProcessing) {
    for (const [locale, text] of Object.entries(fixture.processingLabels)) {
      assert.equal(documentTransferProgressTextV1(0, null, locale), text);
      assert.equal(documentTransferProgressTextV1(law.bytes, law.bytes, locale), `${law.bytes}/${law.bytes}`);
      assert.equal(documentTransferProgressTextV1(3, null, locale), "3/?");
    }
  }
  assert.equal(result.status, law.status);
  assert.equal(result.reason, law.reason);
  assert.equal(result.notice, law.notice);
  if (result.notice) {
    for (const language of ["en-US", "de-CH"]) {
      const label = documentTransferNoticeTextV1(result.notice, name, language, law.limit);
      assert.ok(label.includes(name));
      assert.ok(!label.includes("{limit}"));
      if (law.formattedLimit) assert.ok(label.includes(law.formattedLimit), label);
    }
  }
});

test("Chromium picker reports an empty file and keeps a valid file cancellable through settlement", async () => {
  const bundle = await Bun.build({
    target: "browser", format: "esm", entrypoints: [fileURLToPath(new URL(
      '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🧱️elements/🔌️PluginRuntime/🚚️handle-turn-drive/original-media-pick.ts',
      import.meta.url,
    ))],
  });
  assert.ok(bundle.success, JSON.stringify(bundle.logs));
  const module = await bundle.outputs[0]!.text();
  const browser = await chromium.launch({ channel: "chrome" });
  try {
    const page = await browser.newPage();
    await page.setContent('<input aria-label="BRep file" type="file" accept=".sbrep">');
    const input = page.getByLabel("BRep file");
    for (const [fileName, size] of [["Empty.sbrep", 0], ["Panel.sbrep", 12]] as const) {
      await input.setInputFiles({ name: fileName, mimeType: "application/octet-stream", buffer: Buffer.alloc(size, 42) });
      const observed = await page.evaluate(async ({ module, loan }) => {
        const url = URL.createObjectURL(new Blob([module], { type: "text/javascript" }));
        try {
          const { originalMediaFailureNoticeV1, pickOriginalMedia } = await import(url);
          const input = document.querySelector("input")!;
          const selected = [...input.files!];
          const cancel = new AbortController();
          const progress: Array<[number, number | null]> = [];
          const events: string[] = [];
          let finished = false;
          const status = await pickOriginalMedia({ loan, maximumFileBytes: 4096 }, {
            current: () => true,
            async cross(frame: { kind: string }, bytes?: Uint8Array, _owned?: unknown, signal?: AbortSignal) {
              events.push(frame.kind);
              if (frame.kind === "page" && bytes?.length !== selected[0]!.size) throw new Error("Requested extent changed");
              if (frame.kind === "complete") {
                if (finished || progress.at(-1)?.[1] !== null || signal !== cancel.signal) throw new Error("Processing has no active cancellable state");
                cancel.abort();
                signal.throwIfAborted();
              }
            },
          }, async () => selected, () => true, () => ({
            signal: cancel.signal,
            progress(done: number, total: number | null) { progress.push([done, total]); },
            finish() { finished = true; },
          })).catch(originalMediaFailureNoticeV1);
          return { name: selected[0]!.name, status, events, finished };
        } finally { URL.revokeObjectURL(url); }
      }, { module, loan });
      assert.deepEqual(observed, size === 0
        ? { name: fileName, status: "import-empty-file", events: ["cancel"], finished: true }
        : { name: fileName, status: "cancelled", events: ["begin", "page", "complete", "cancel"], finished: true });
    }
  } finally { await browser.close(); }
}, 30_000);
