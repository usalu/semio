/** 🎬️ Exercises real browser media controls and retained file assets with generated diagnostic fixtures. */
import { readFileSync } from "node:fs";
import { blockElement, blocks, clearNote, deliver, insert, persisted, ready, scene, settled, spot, stored, until } from "./🐍️journey-lib.mjs";

function silence() {
  const samples = 8000;
  const wav = Buffer.alloc(44 + samples, 128);
  wav.write("RIFF", 0); wav.writeUInt32LE(36 + samples, 4); wav.write("WAVEfmt ", 8);
  wav.writeUInt32LE(16, 16); wav.writeUInt16LE(1, 20); wav.writeUInt16LE(1, 22);
  wav.writeUInt32LE(8000, 24); wav.writeUInt32LE(8000, 28); wav.writeUInt16LE(1, 32);
  wav.writeUInt16LE(8, 34); wav.write("data", 36); wav.writeUInt32LE(samples, 40);
  return wav;
}

async function videoFixture(page) {
  return page.evaluate(async () => {
    const mime = ["video/webm;codecs=vp8", "video/webm"].find(type => window.MediaRecorder?.isTypeSupported(type));
    const canvas = document.createElement("canvas");
    if (!mime || typeof canvas.captureStream !== "function") return null;
    canvas.width = canvas.height = 32;
    const context = canvas.getContext("2d");
    if (!context) return null;
    context.fillStyle = "#365b87"; context.fillRect(0, 0, 32, 32);
    const stream = canvas.captureStream(10);
    const recorder = new MediaRecorder(stream, { mimeType: mime });
    const chunks = [];
    recorder.ondataavailable = event => { if (event.data.size) chunks.push(event.data); };
    const done = new Promise((resolve, reject) => { recorder.onstop = resolve; recorder.onerror = reject; });
    recorder.start();
    let frame = 0;
    const timer = setInterval(() => { context.fillStyle = frame++ % 2 ? "#365b87" : "#d2a35a"; context.fillRect(0, 0, 32, 32); }, 100);
    await new Promise(resolve => setTimeout(resolve, 1200));
    clearInterval(timer);
    recorder.stop(); await done; stream.getTracks().forEach(track => track.stop());
    const bytes = new Uint8Array(await new Blob(chunks, { type: mime }).arrayBuffer());
    let binary = ""; for (const byte of bytes) binary += String.fromCharCode(byte);
    return { base64: btoa(binary), mime: "video/webm", size: bytes.length };
  });
}

async function add(page, name, mime, bytes, x) {
  const before = await blocks(page);
  await deliver(page, "drop", { files: [{ name, type: mime, base64: bytes }] }, await spot(page, x, 0.55));
  const all = await until(page, now => now.length > before.length, 30000);
  return all.find(block => !before.some(previous => previous.id === block.id));
}

async function player(page, check, block, tag, mime, phase) {
  const within = blockElement(page, block.id);
  const element = within.locator(tag);
  const supported = await page.evaluate(([tag, mime]) => document.createElement(tag).canPlayType(mime) !== "", [tag, mime]);
  await Promise.race([
    element.waitFor({ state: "attached", timeout: 15000 }).catch(() => {}),
    within.getByRole("status").waitFor({ state: "visible", timeout: 15000 }).catch(() => {}),
  ]);
  if (!supported) {
    const notice = await within.getByRole("status").allInnerTexts();
    check(`${phase}: unsupported ${tag} reports a labeled failure`, notice.some(text => /Media unavailable|Medium nicht verfügbar/u.test(text)), notice);
    return;
  }
  const present = await element.count();
  check(`${phase}: supported ${tag} exposes native labeled controls`, present === 1 && await element.getAttribute("controls") !== null && Boolean(await element.getAttribute("aria-label")));
  if (!present) return;
  const played = await element.evaluate(async media => {
    media.muted = true;
    try { await media.play(); const result = !media.paused && media.readyState >= 2; media.pause(); return { result, error: media.error?.code ?? null, ready: media.readyState }; }
    catch (error) { return { result: false, error: String(error), ready: media.readyState }; }
  });
  check(`${phase}: supported ${tag} plays`, played.result, played);
}

export const mediaFileReload = {
  async run(page, { check, shot }) {
    await clearNote(page);
    const empty = await insert(page, "note.media", await spot(page, 0.2, 0.18));
    check("a new media widget explains its empty state", Boolean(empty) && await blockElement(page, empty.id).getByText(/^(No audio or video|Kein Audio oder Video)$/u).isVisible().catch(() => false));
    const before = await stored(page);
    const audio = await add(page, "silence.wav", "audio/wav", silence().toString("base64"), 0.2);
    check("a local audio file creates a media widget", audio?.widget === "note.media", audio?.widget);
    const video = await videoFixture(page);
    check("the browser can record a local diagnostic video", Boolean(video?.size), video?.size);
    const movie = video?.size ? await add(page, "diagnostic.webm", video.mime, video.base64, 0.5) : null;
    check("a local video file creates a media widget", movie?.widget === "note.media", movie?.widget);
    const fileBytes = Buffer.from([0, 1, 2, 127, 128, 254, 255, 13, 10, 65, 66, 0]);
    const file = await add(page, "example.bin", "application/octet-stream", fileBytes.toString("base64"), 0.8);
    check("a local file creates a file widget", file?.widget === "note.file", file?.widget);
    if (audio?.widget === "note.media") await player(page, check, audio, "audio", "audio/wav", "before reload");
    if (movie?.widget === "note.media") await player(page, check, movie, "video", "video/webm", "before reload");
    await settled(page); await persisted(page, before.digest, 45000);
    const assets = (await scene(page)).document.assets;
    check("the imported payloads are present in the document", Object.keys(assets ?? {}).length >= 3, Object.keys(assets ?? {}).length);
    await page.reload({ waitUntil: "domcontentloaded" }); await ready(page);
    const restored = await until(page, all => [empty, audio, movie, file].every(block => block && all.some(item => item.id === block.id)), 45000);
    check("media and file blocks survive reload", [empty, audio, movie, file].every(block => block && restored.some(item => item.id === block.id)), restored.map(item => item.widget));
    check("the imported payloads survive reload unchanged", JSON.stringify((await scene(page)).document.assets) === JSON.stringify(assets));
    if (audio?.widget === "note.media") await player(page, check, audio, "audio", "audio/wav", "after reload");
    if (movie?.widget === "note.media") await player(page, check, movie, "video", "video/webm", "after reload");
    if (file?.widget === "note.file") {
      const within = blockElement(page, file.id);
      check("the retained file still has its name", await within.getByText("example.bin", { exact: true }).count() > 0);
      const control = within.getByRole("button", { name: /^(Download|Herunterladen)$/u });
      const offered = await control.isVisible().catch(() => false);
      check("the retained file offers a localized download control", offered);
      if (offered) {
        await control.focus();
        check("the download control accepts keyboard focus", await control.evaluate(button => button === document.activeElement));
        const pending = page.waitForEvent("download", { timeout: 20000 }).catch(() => null);
        await control.press("Space");
        const download = await pending;
        check("the retained file produces a download with the keyboard", Boolean(download));
        if (download) {
          const failure = await download.failure();
          const path = failure ? null : await download.path();
          const bytes = path ? readFileSync(path) : null;
          check("the downloaded file keeps its original filename", download.suggestedFilename() === "example.bin", download.suggestedFilename());
          check("the downloaded file keeps its exact original bytes", Boolean(bytes?.equals(fileBytes)), { expected: fileBytes.length, actual: bytes?.length, failure });
        }
      }
    }
    await shot(page, "media-reloaded");
  },
};
