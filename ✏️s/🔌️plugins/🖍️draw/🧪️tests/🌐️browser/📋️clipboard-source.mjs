/** 📋️ Exercises the shell's clipboard source choice after an injected denied system write. */
import assert from "node:assert/strict";
import { createCanvas, loadImage } from "@napi-rs/canvas";
import fixture from "./📋️clipboard-source.json" with { type: "json" };

export function clipboardFixturePngV1(indices) {
  const { width, height, palette } = fixture;
  assert.equal(indices.length, width * height, "Each source pixel needs a palette index");
  const rgba = Uint8ClampedArray.from(indices.flatMap(index => {
    assert(palette[index], "Unknown clipboard fixture palette index");
    return palette[index];
  }));
  const canvas = createCanvas(width, height), context = canvas.getContext("2d");
  const image = context.createImageData(width, height);
  image.data.set(rgba);
  context.putImageData(image, 0, 0);
  return { bytes: canvas.toBuffer("image/png"), rgba, width, height };
}

function pngUri(href) {
  return typeof href === "string" && href.startsWith("data:image/png;base64,") ? href.slice("data:image/png;base64,".length) : undefined;
}

export async function assertClipboardSourceImageV1(saved, hrefs, expected) {
  assert.equal(saved.layers?.length, 1, "Exactly one explicit clipboard image should be imported");
  const [layer] = saved.layers;
  assert.equal(layer.kind, "image", "The current clipboard must import an image layer");
  const asset = saved.assets?.[layer.imageKey];
  assert.equal(asset?.mediaType, "image/png");
  assert.equal(asset.source?.kind, "inline");
  assert.equal(hrefs.length, 1, "The SVG must embed exactly the imported clipboard image");
  assert.equal(pngUri(hrefs[0]), asset.source.data, "SVG embedded bytes must match the saved clipboard asset");
  const original = Buffer.from(asset.source.data, "base64");
  assert.equal(original.toString("base64"), asset.source.data, "The saved PNG must be canonical base64");
  const image = await loadImage(original);
  assert.deepEqual([image.width,image.height],[expected.width,expected.height],"The clipboard image keeps its source dimensions");
  const context = createCanvas(image.width,image.height).getContext("2d");
  context.drawImage(image,0,0);
  assert.deepEqual(context.getImageData(0,0,image.width,image.height).data, expected.rgba, "The chosen clipboard image keeps its source pixels");
  return { width:image.width, height:image.height, bytes:original.length };
}

/** 🚫 Installs a test-only Clipboard API that denies writes and detects asynchronous reads. */
export function denyClipboardAccessProbeV1() {
  const probe = { writes: 0, reads: 0 };
  Object.defineProperty(globalThis, "__drawClipboardAccess", { value: probe });
  const denied = () => Promise.reject(new DOMException("Test clipboard access refused", "NotAllowedError"));
  const write = () => { probe.writes++; return denied(); };
  const read = () => { probe.reads++; return denied(); };
  Object.defineProperty(navigator, "clipboard", { configurable: true, value: { write, writeText: write, read, readText: read } });
}

async function offerNativeClipboardSource(draw, png, meta) {
  const surface = draw.page.locator("[data-drawing-surface]").first();
  await surface.focus();
  const carried = await surface.evaluate((element, { encoded, meta }) => {
    const bytes = Uint8Array.from(atob(encoded), character => character.charCodeAt(0));
    const data = new DataTransfer();
    data.items.add(new File([bytes], "clipboard-source.png", { type: "image/png" }));
    const key = new KeyboardEvent("keydown", { key: "v", code: "KeyV", bubbles: true, cancelable: true, metaKey: meta, ctrlKey: !meta });
    const paste = new ClipboardEvent("paste", { bubbles: true, cancelable: true, clipboardData: data });
    element.dispatchEvent(key);
    element.dispatchEvent(paste);
    return paste.defaultPrevented;
  }, { encoded: png.bytes.toString("base64"), meta });
  assert(carried, "The shell must capture the native clipboard event");
}

export async function clipboardSourceJourneyV1(draw, { locale, mod, anchor }) {
  const { title, retained, system, submit, cancel } = fixture.locales[locale];
  const chooser = draw.page.getByRole("dialog", { name: title, exact: true });
  const counters = () => draw.page.evaluate(() => ({ ...globalThis.__drawClipboardAccess }));
  const accepted = clipboardFixturePngV1(fixture.accept), discarded = clipboardFixturePngV1(fixture.discard);
  const saved = async () => JSON.parse(await draw.saved());
  const cut = async () => {
    await draw.rectangle(anchor, 1);
    const [original] = (await saved()).layers;
    const before = await counters();
    await draw.key(mod + "+x");
    await draw.counts(0);
    await draw.page.waitForFunction(writes => globalThis.__drawClipboardAccess.writes > writes, before.writes);
    return original;
  };
  const offer = async png => {
    await offerNativeClipboardSource(draw,png,mod === "Meta");
    await chooser.waitFor({state:"visible"});
    assert(await chooser.getByRole("radio",{name:retained,exact:true}).isChecked(),"The retained cut must be preselected");
  };
  const reads = (await counters()).reads;
  const original = await cut();
  await offer(discarded);
  await chooser.getByRole("button",{name:submit,exact:true}).click();
  await chooser.waitFor({state:"detached"});
  await draw.counts(1);
  const [restored] = (await saved()).layers;
  assert.equal(restored.kind, original.kind);
  assert.deepEqual(restored.rect, original.rect, "The retained choice restores the cut rectangle geometry");
  await draw.key(mod + "+z");
  await draw.counts(0);

  await cut();
  await offer(discarded);
  await chooser.getByRole("button",{name:cancel,exact:true}).click();
  await chooser.waitFor({state:"detached"});
  assert.deepEqual((await saved()).layers,[], "Cancelling paste must leave the drawing empty");
  await offer(accepted);
  await chooser.getByRole("radio",{name:system,exact:true}).check();
  await chooser.getByRole("button",{name:submit,exact:true}).click();
  await chooser.waitFor({state:"detached"});
  await draw.counts(1);
  const image = await saved();
  const svg = await draw.exportSvg();
  const hrefs = await draw.page.evaluate(svg => {
    const document = new DOMParser().parseFromString(svg,"image/svg+xml");
    if (document.querySelector("parsererror") || document.documentElement.localName !== "svg") throw Error("Draw returned invalid SVG");
    return Array.from(document.getElementsByTagNameNS("http://www.w3.org/2000/svg","image"), image =>
      image.getAttribute("href") ?? image.getAttributeNS("http://www.w3.org/1999/xlink","href"));
  }, svg);
  const source = await assertClipboardSourceImageV1(image,hrefs,accepted);
  const access = await counters();
  assert.equal(access.reads,reads,"The browser event must supply the clipboard data without a permission read");
  return { restored:restored.rect, source, writesDenied:access.writes, clipboardInput:"injected-browser-event" };
}
