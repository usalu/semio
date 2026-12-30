/** 📴️ Candidate: exact local audio survives a fresh, controlled offline release tab. */
import { blockElement, blocks, clearNote, deliver, persisted, ready, scene, servedSiteIdentity, settled, spot, stored, until } from "./🐍️journey-lib.mjs";

export function diagnosticWav() {
  const samples = 16000, bytes = Buffer.alloc(44 + samples, 128);
  bytes.write("RIFF", 0); bytes.writeUInt32LE(36 + samples, 4); bytes.write("WAVEfmt ", 8);
  bytes.writeUInt32LE(16, 16); bytes.writeUInt16LE(1, 20); bytes.writeUInt16LE(1, 22);
  bytes.writeUInt32LE(8000, 24); bytes.writeUInt32LE(8000, 28); bytes.writeUInt16LE(1, 32); bytes.writeUInt16LE(8, 34);
  bytes.write("data", 36); bytes.writeUInt32LE(samples, 40);
  return bytes;
}

/** 🚪️ Retire every live page before an offline remount; the context and its persisted storage stay alive. */
export async function closeOfflineOriginV1(page, context) {
  const pages = context.pages();
  if (pages.length !== 1 || pages[0] !== page || page.isClosed()) throw Error("offline asset origin must be the only live page");
  await page.close();
  if (!page.isClosed() || context.pages().length !== 0) throw Error("offline asset origin did not close completely");
}

export async function offlineAssetRemount(page, { check, context, open, artifact, faults }) {
  const identity = await servedSiteIdentity();
  check("the journey uses the exact release artifact", identity?.profile === "release" && Boolean(artifact) && identity.artifact === artifact, identity);
  const bytes = diagnosticWav(), expected = bytes.toString("base64");
  await clearNote(page);
  const before = await stored(page), previous = await blocks(page);
  await deliver(page, "drop", { files: [{ name: "offline-proof.wav", type: "audio/wav", base64: expected }] }, await spot(page, 0.4, 0.5));
  const imported = (await until(page, all => all.some(block => !previous.some(old => old.id === block.id) && block.widget === "note.media"), 30000)).find(block => !previous.some(old => old.id === block.id) && block.widget === "note.media");
  check("audio import creates a media block", Boolean(imported), imported?.id);
  if (!imported) throw Error("offline audio import did not produce a media block");
  await settled(page);
  const saved = await persisted(page, before.digest, 45000);
  check("audio import reached persistent storage", saved.records > 0 && saved.digest !== before.digest);
  const originalAssets = JSON.stringify((await scene(page)).document.assets);
  await page.waitForFunction(() => navigator.serviceWorker.controller?.scriptURL.endsWith("/offline-worker.js"), undefined, { timeout: 120000 });
  if (faults().length) throw Error("browser faults occurred before offline remount");
  await closeOfflineOriginV1(page, context);
  check("origin page closed before offline remount", page.isClosed() && context.pages().length === 0);
  const traffic = [];
  const observe = request => { const url = new URL(request.url()); traffic.push({ path: url.protocol === "http:" || url.protocol === "https:" ? url.origin + url.pathname : url.protocol, range: request.headers()["range"] ?? null }); };
  context.on("request", observe);
  try {
    await context.setOffline(true);
    const offline = await open({ boot: false });
    await ready(offline, 30000);
    const controller = await offline.evaluate(() => navigator.serviceWorker.controller?.scriptURL ?? null);
    check("fresh offline tab is controlled", controller?.endsWith("/offline-worker.js"), controller);
    const restored = await until(offline, all => all.some(block => block.id === imported.id && block.widget === "note.media"), 45000);
    check("fresh offline tab restores the media block", restored.some(block => block.id === imported.id && block.widget === "note.media"));
    check("offline projection retains the same assets", JSON.stringify((await scene(offline)).document.assets) === originalAssets);
    const audio = blockElement(offline, imported.id).locator("audio");
    await audio.waitFor({ state: "attached", timeout: 30000 });
    const result = await audio.evaluate(async media => {
      const wait = (event, test) => new Promise((resolve, reject) => { if (test()) return resolve(); const timer = setTimeout(() => { media.removeEventListener(event, done); reject(Error(event + " timeout")); }, 10000); function done() { if (!test()) return; clearTimeout(timer); media.removeEventListener(event, done); resolve(); } media.addEventListener(event, done); });
      media.muted = true;
      await wait("loadedmetadata", () => media.readyState >= 1 && Number.isFinite(media.duration));
      const src = media.currentSrc || media.src;
      const response = await fetch(src);
      if (!response.ok) throw Error("asset fetch failed: " + response.status);
      const data = new Uint8Array(await response.arrayBuffer());
      let binary = ""; for (const byte of data) binary += String.fromCharCode(byte);
      await media.play();
      await wait("timeupdate", () => !media.paused && media.currentTime > 0.02);
      media.currentTime = 1;
      await wait("seeked", () => !media.seeking && Math.abs(media.currentTime - 1) < 0.25);
      const value = { src, base64: btoa(binary), duration: media.duration, time: media.currentTime, paused: media.paused, error: media.error?.code ?? null };
      media.pause(); return value;
    });
    const source = new URL(result.src);
    check("offline source yields exact imported WAV bytes", result.base64 === expected, { bytes: bytes.length, source: source.protocol });
    check("offline audio plays and seeks", result.error === null && !result.paused && result.duration > 1 && Math.abs(result.time - 1) < 0.25, { duration: result.duration, time: result.time, error: result.error });
    check("asset URL and range observations recorded", true, { source: source.protocol === "http:" || source.protocol === "https:" ? source.origin + source.pathname : source.protocol, requests: traffic });
    check("no browser faults occurred", faults().length === 0, faults());
  } finally { context.off("request", observe); await context.setOffline(false); }
}
