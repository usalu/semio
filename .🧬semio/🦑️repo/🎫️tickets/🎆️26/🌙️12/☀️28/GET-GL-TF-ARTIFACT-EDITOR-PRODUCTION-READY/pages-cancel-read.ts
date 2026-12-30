import assert from "node:assert/strict";
import type { Page } from "playwright";

const chunkBytes = 256 * 1024;

export async function verifyDroppedFileReadCancellation(page: Page, bytes: Uint8Array, replace?: () => Promise<void>) {
  const name = replace === undefined ? "cancel-held-file-read.glb" : "superseded-held-file-read.glb";
  const task = page.locator('[data-semio-file-intake-band][role="status"]').filter({ hasText: name });
  const canvas = page.locator(".semio-world-3d-host canvas").first();
  const test = await canvas.evaluateHandle((surface, { name, base64, chunkBytes }) => {
    const bytes = Uint8Array.from(atob(base64), value => value.charCodeAt(0));
    const transfer = new DataTransfer();
    transfer.items.add(new File([bytes], name, { type: "model/gltf-binary" }));
    const file = transfer.files[0]!;
    const files = Object.assign([file], { item: (index: number) => index === 0 ? file : null });
    Object.defineProperty(transfer, "files", { configurable: true, value: files });
    const slice = file.slice.bind(file);
    const pausedSlices = new WeakSet<Blob>();
    const { promise, resolve } = Promise.withResolvers<void>();
    let paused = false;
    file.slice = (start, end, contentType) => {
      const part = slice(start, end, contentType);
      if (start === chunkBytes) {
        pausedSlices.add(part);
        const read = part.arrayBuffer.bind(part);
        part.arrayBuffer = async () => {
          paused = true;
          await promise;
          return read();
        };
      }
      return part;
    };
    const read = FileReader.prototype.readAsArrayBuffer;
    let heldReader: { reader: FileReader; blob: Blob } | undefined;
    const waitForCancel = function (this: FileReader, blob: Blob) {
      if (pausedSlices.has(blob)) {
        heldReader = { reader: this, blob };
        paused = true;
        return;
      }
      read.call(this, blob);
    };
    FileReader.prototype.readAsArrayBuffer = waitForCancel;
    const release = () => {
      if (FileReader.prototype.readAsArrayBuffer === waitForCancel) FileReader.prototype.readAsArrayBuffer = read;
      file.slice = slice;
      Reflect.deleteProperty(transfer, "files");
      if (heldReader !== undefined) {
        const { reader, blob } = heldReader;
        heldReader = undefined;
        if (reader.onload !== null) read.call(reader, blob);
      }
      resolve();
    };
    const bounds = surface.getBoundingClientRect();
    const option = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: bounds.x + bounds.width / 2, clientY: bounds.y + bounds.height / 2 };
    try {
      surface.dispatchEvent(new DragEvent("dragover", option));
      const accepted = !surface.dispatchEvent(new DragEvent("drop", option));
      return { accepted, paused: () => paused, release };
    } catch (error) {
      release();
      throw error;
    }
  }, { name, base64: Buffer.from(bytes).toString("base64"), chunkBytes });
  try {
    assert.ok(await test.evaluate(state => state.accepted), "The viewport refused the controlled drop");
    await page.waitForFunction(state => state.paused(), test, { timeout: 20_000 });
    const progress = task.getByRole("progressbar");
    await progress.waitFor({ timeout: 20_000 });
    const completed = Number(await progress.getAttribute("value"));
    const total = Number(await progress.getAttribute("max"));
    assert.equal(completed, chunkBytes);
    assert.equal(total, bytes.length);
    assert.ok(completed > 0 && completed < total, `Expected partial file intake, got ${completed} / ${total} bytes`);
    if (replace === undefined) {
      await task.getByRole("button", { name: "Cancel", exact: true }).click({ timeout: 20_000 });
    } else {
      await replace();
    }
    await task.waitFor({ state: "hidden", timeout: 20_000 });
    await test.evaluate(state => state.release());
    return Math.round(100 * completed / total);
  } finally {
    await test.evaluate(state => state.release());
    await test.dispose();
  }
}
