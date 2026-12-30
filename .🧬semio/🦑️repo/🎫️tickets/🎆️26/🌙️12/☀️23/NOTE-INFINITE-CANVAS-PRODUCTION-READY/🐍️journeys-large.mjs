/** 🐘️ Large notes: 100 KB of text, 5,000 blocks and several megabytes of assets, each then edited, undone and reloaded. */
import { createHash, randomFillSync } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { PNG } from "pngjs";
import { checkExport, exportFormats } from "./🐍️export-checks.mjs";
import { exportAs } from "./🐍️journeys-shell.mjs";
import { blocks, clearNote, deliver, insert, mod, openFile, plain, ready, settled, spot, persisted, stored, until, focusCanvas } from "./🐍️journey-lib.mjs";

const noise = (side, seed) => {
  const picture = new PNG({ width: side, height: side });
  randomFillSync(picture.data);
  picture.data[0] = seed;
  return PNG.sync.write(picture).toString("base64");
};

export function document5000(count) {
  const columns = Math.ceil(Math.sqrt(count));
  const block = (index) => {
    const base = { id: `big-${index}`, name: `Block ${index}`, x: (index % columns) * 200, y: Math.floor(index / columns) * 140, width: 180, height: 120, rotation: 0, visible: true, locked: false };
    if (index % 3 === 0) return { kind: "widget", ...base, widget: "note.sticky", state: JSON.stringify({ color: "yellow", text: `Sticky ${index}` }) };
    if (index % 3 === 1) return { kind: "math", ...base, tex: "a^2+b^2=c^2", displayMode: true };
    return { kind: "text", ...base, paragraphs: [{ runs: [{ text: `Block ${index}: the quick brown fox` }] }], fontSize: 16, fontWeight: "normal", align: "left" };
  };
  return JSON.stringify({ schema: "note.document", id: "note-big", title: "Big", blocks: Array.from({ length: count }, (_, index) => block(index)), gridVisible: true, gridSpacing: 32, gridSubdivisions: 4, gridOpacity: 0.35, snapEnabled: false, snapGridSpacing: 8, pencilWidth: 2, eraserRadius: 12, assets: {} });
}

/** 🗄️ Key and byte length of every record of the browser backbone, blobs included. */
const records = (page, capture = false) => page.evaluate(async (captureArchive) => {
  const database = await new Promise((resolve) => {
    const request = indexedDB.open("semio.backbone");
    request.onsuccess = () => resolve(request.result);
  });
  const store = database.transaction("documents").objectStore("documents");
  const ask = (request) => new Promise((resolve) => (request.onsuccess = () => resolve(request.result)));
  const [keys, values] = await Promise.all([ask(store.getAllKeys()), ask(store.getAll())]);
  database.close();
  const rows = keys.map((key, index) => [String(key), values[index].mirror?.staged?.archive ?? values[index].archive]);
  const entries = rows.map(([key, archive]) => [key.replace("\u0000", " | "), archive?.length ?? null]);
  const active = captureArchive && rows.find(([key, archive]) => key.startsWith("browser:data/os/autosave/note-") && archive?.length)?.[1];
  if (!active) return { entries, archive: null };
  let bytes = "";
  for (let offset = 0; offset < active.length; offset += 16384) bytes += String.fromCharCode(...active.subarray(offset, offset + 16384));
  return { entries, archive: btoa(bytes) };
}, capture);

/** 🔁️ Edit, undo and reload on an already large note; every step is timed and the actor must still answer at the end. */
async function survives(page, { check, shot, out, lines }, label, holds, record) {
  const initial = await stored(page);
  const started = Date.now();
  const before = (await blocks(page)).length;
  const added = await insert(page, "math", await spot(page, 0.93, 0.9)).catch(() => null);
  record.editMs = Date.now() - started;
  check(`${label}: an edit still works`, Boolean(added), { ms: record.editMs, before, after: (await blocks(page)).length });
  if (!added) return;
  const edited = await persisted(page, initial.digest, 60000);
  check(`${label}: the edit is written to storage`, Boolean(edited.digest && edited.digest !== initial.digest));
  await focusCanvas(page);
  await page.keyboard.press(`${mod}+z`);
  check(`${label}: undo takes it back`, (await until(page, (all) => all.length === before, 30000)).length === before, (await blocks(page)).length);
  const undone = await persisted(page, edited.digest, 60000);
  check(`${label}: the undo is written to storage`, Boolean(undone.digest && undone.digest !== edited.digest));
  const snapshot = await records(page, true);
  record.storedBeforeReload = snapshot.entries;
  if (snapshot.archive) writeFileSync(join(out, "before-reload.semio-archive"), Buffer.from(snapshot.archive, "base64"));
  const reload = Date.now();
  const reloadFaultsFrom = lines.length;
  await page.reload({ waitUntil: "domcontentloaded" });
  const booted = await ready(page, 120000).then(() => true, (error) => {
    check(`${label}: it boots after a reload`, false, String(error.message).slice(0, 200));
    return false;
  });
  record.storedAfterReload = (await records(page)).entries;
  writeFileSync(join(out, "large.json"), JSON.stringify(record, null, 2));
  if (!booted) return;
  const all = await until(page, (items) => holds(items) || lines.slice(reloadFaultsFrom).some((line) => line.includes("plugin.actor-instance-lost")), 120000);
  record.reloadMs = Date.now() - reload;
  check(`${label}: the content is there after a reload`, holds(all), { blocks: all.length, ms: record.reloadMs });
  const again = await insert(page, "note.sticky", await spot(page, 0.9, 0.85)).catch(() => null);
  check(`${label}: the actor still answers after the reload`, Boolean(again));
  await shot(page, label);
}

export const large = {
  "large-asset-archive-reopen": {
    optIn: true,
    async run(page, { check, lines }) {
      const capture = fileURLToPath(new URL("./🗑️generated/large-assets-regression.semio-archive", import.meta.url));
      const hasImages = (items) => items.length === 24 && items.every((item) => item.kind === "image");
      const digest = createHash("sha256").update(readFileSync(capture)).digest("hex");
      check("the original captured archive is intact", digest === "ac3288a5939b2c387be213b856d2b3376a6bd044d324979425013efd9c4c9d62", { digest });
      if (digest !== "ac3288a5939b2c387be213b856d2b3376a6bd044d324979425013efd9c4c9d62") return;
      await clearNote(page);
      const baseline = await stored(page);
      const started = Date.now();
      const faultsFrom = lines.length;
      await openFile(page, capture);
      const opened = await until(page, (items) => hasImages(items) || lines.slice(faultsFrom).some((line) => line.includes("plugin.actor-instance-lost")), 120000);
      check("the captured archive opens with all 24 images", hasImages(opened), { blocks: opened.length, ms: Date.now() - started });
      if (!hasImages(opened)) return;
      const saved = await persisted(page, baseline.digest, 60000);
      check("the opened archive reaches device storage", Boolean(saved.digest && saved.digest !== baseline.digest));
      const originalDocument = await settled(page);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page, 120000);
      const restored = await until(page, hasImages, 120000);
      check("all 24 images survive reload", hasImages(restored), { blocks: restored.length });
      if (hasImages(restored)) check("the entire opened document survives reload", await settled(page) === originalDocument);
    },
  },

  "large-single-items": {
    async run(page, tools) {
      const { check, shot, expect, out, lines } = tools;
      expect(/OwnershipLimit|notice /);
      const sizes = [["200 KB", 230], ["1 MB", 520], ["3 MB", 900]];
      const record = [];
      for (const [label, side] of sizes) {
        for (const shrunk of [false, true]) {
          await page.reload({ waitUntil: "domcontentloaded" });
          await ready(page);
          await clearNote(page);
          const name = `${label} ${shrunk ? "picture through the canvas (shrunk if it shrinks)" : "file sent as it is"}`;
          const base64 = noise(side, side % 255);
          const item = shrunk ? { name: `p${side}.png`, type: "image/png", base64 } : { name: `f${side}.bin`, type: "application/octet-stream", base64 };
          const from = lines.length;
          const started = Date.now();
          await deliver(page, "drop", { files: [item] }, await spot(page, 0.4, 0.4));
          const all = await until(page, (now) => now.length >= 1, 60000);
          const notices = await page.locator("[data-semio-transient-notice]").allInnerTexts();
          const row = { name, kilobytes: Math.round((base64.length * 3) / 4000), arrived: all.length >= 1, ms: Date.now() - started, notices: notices.filter((text) => !/Opening example|Beispiel/.test(text)) };
          check(`${name}: it arrives or a notice says why not`, row.arrived || row.notices.length > 0, row);
          const save = Date.now();
          await insert(page, "math", await spot(page, 0.85, 0.8)).catch(() => null);
          await persisted(page, "", 120000);
          row.nextSaveMs = Date.now() - save;
          row.continuation = lines.slice(from).filter((line) => /continuation/i.test(line)).slice(-2).map((line) => line.slice(0, 220));
          check(`${name}: the next edit is saved within 30 s`, row.nextSaveMs < 30000 && (await blocks(page)).length >= (row.arrived ? 2 : 1), { ms: row.nextSaveMs, continuation: row.continuation });
          if (row.arrived) {
            await page.reload({ waitUntil: "domcontentloaded" });
            const booted = await ready(page, 120000).then(() => true, () => false);
            row.survives = booted && (await until(page, (now) => now.length >= 2, 30000)).length >= 2;
            check(`${name}: it survives a reload`, row.survives, row);
          }
          record.push(row);
          writeFileSync(join(out, "items.json"), JSON.stringify(record, null, 2));
          await shot(page, name);
        }
      }
    },
  },

  "export-with-image": {
    async run(page, { check, out }) {
      const picture = new PNG({ width: 64, height: 48 });
      for (let at = 0; at < picture.data.length; at += 4) picture.data.set([at % 256, 80, 200, 255], at);
      const asset = { mime: "image/png", data: `data:image/png;base64,${PNG.sync.write(picture).toString("base64")}`, width: 64, height: 48 };
      const block = { kind: "image", id: "export-picture", name: "Picture", x: 900, y: 0, width: 160, height: 120, rotation: 0, visible: true, locked: false, imageKey: "export-asset", assetKey: "export-asset" };
      await deliver(page, "paste", { strings: { "application/x-semio-ink+json": JSON.stringify({ schema: "ink.clipboard", blocks: [block], assets: { "export-asset": asset } }) } });
      const all = await until(page, (now) => now.some((entry) => entry.kind === "image"), 20000);
      check("an image block is in the note", all.some((entry) => entry.kind === "image"), all.filter((entry) => entry.kind === "image"));
      await settled(page);
      for (const id of ["pdf", "png", "svg", "html", "json"]) {
        try {
          const file = await exportAs(page, exportFormats().find((format) => format.id === id), "en", out);
          const result = await checkExport(id, file.bytes, id === "pdf" ? ["Welcome"] : []);
          check(`${id} exports with the picture`, true, result);
          if (id === "svg") check("the svg holds the picture", /<image\b/.test(file.bytes.toString("utf8")));
          if (id === "html") check("the html holds the picture", /<img\b/.test(file.bytes.toString("utf8")));
          if (id === "pdf") check("the pdf holds an image object", /\/Subtype\s*\/Image/.test(file.bytes.toString("latin1")));
        } catch (error) {
          check(`${id} exports with the picture`, false, String(error.message).slice(0, 300));
          await page.keyboard.press("Escape");
        }
      }
    },
  },

  "large-text": {
    async run(page, tools) {
      const record = {};
      await clearNote(page);
      const paragraph = "Semio note keeps long writing. Ein längerer Absatz mit Umlauten, damit die Bytes zählen. ";
      const text = Array.from({ length: 100 }, (_, index) => `${index} ${paragraph.repeat(11)}`).join("\n");
      record.bytes = Buffer.byteLength(text);
      const started = Date.now();
      await deliver(page, "paste", { strings: { "text/plain": text } });
      const size = (all) => all.reduce((sum, block) => sum + Buffer.byteLength(plain(block)), 0);
      const whole = await until(page, (now) => size(now) > record.bytes * 0.95, 20000);
      tools.check("100 KB of text can be pasted at once", size(whole) > record.bytes * 0.95, { bytes: size(whole), of: record.bytes });
      if (size(whole) < record.bytes * 0.95) {
        tools.expect(/OwnershipLimit/);
        await page.reload({ waitUntil: "domcontentloaded" });
        await ready(page);
        await clearNote(page);
      }
      const lines = text.split("\n");
      for (let index = 0; index < lines.length && size(await blocks(page)) < record.bytes * 0.95; index += 30) {
        const had = size(await blocks(page));
        await deliver(page, "paste", { strings: { "text/plain": lines.slice(index, index + 30).join("\n") } });
        const now = await until(page, (all) => size(all) > had, 30000);
        if (size(now) === had) break;
      }
      const all = await blocks(page);
      record.pasteMs = Date.now() - started;
      tools.check("100 KB of text arrives in 30 KB pastes", size(all) > record.bytes * 0.95, { bytes: size(all), of: record.bytes, blocks: all.length, ms: record.pasteMs });
      await settled(page);
      await survives(page, tools, "100 KB text", (now) => size(now) > record.bytes * 0.95, record);
      writeFileSync(join(tools.out, "large.json"), JSON.stringify(record));
      console.log(JSON.stringify(record));
    },
  },

  "large-5000": {
    optIn: true,
    async run(page, tools) {
      const record = {};
      const count = Number(process.env.SEMIO_PERF_BLOCKS ?? 5000);
      const document = JSON.parse(document5000(count));
      record.bytes = JSON.stringify(document).length;
      await clearNote(page);
      const started = Date.now();
      let all = await blocks(page);
      record.chunks = [];
      for (let index = 0; index < count && all.length < count; index += 150) {
        const chunk = Date.now();
        const had = (await blocks(page)).length;
        await deliver(page, "paste", { strings: { "application/x-semio-ink+json": JSON.stringify({ schema: "ink.clipboard", blocks: document.blocks.slice(index, index + 150) }) } });
        const now = await until(page, (every) => every.length > had, 90000);
        if (now.length === had) break;
        record.chunks.push({ blocks: now.length, ms: Date.now() - chunk });
        console.log(JSON.stringify(record.chunks.at(-1)));
      }
      all = await blocks(page);
      record.loadMs = Date.now() - started;
      tools.check(`${count} blocks arrive in pastes of 150`, all.length >= count, { got: all.length, ms: record.loadMs, last: record.chunks.slice(-3) });
      await tools.shot(page, "loaded");
      const reached = all.length;
      await focusCanvas(page);
      await page.keyboard.press(`${mod}+a`);
      await page.waitForTimeout(5000);
      await page.keyboard.press("Delete");
      tools.check(`delete all empties the ${reached}-block note`, (await until(page, (now) => now.length === 0, 120000)).length === 0, (await blocks(page)).length);
      await page.keyboard.press(`${mod}+z`);
      tools.check(`one undo brings all ${reached} blocks back`, (await until(page, (now) => now.length === reached, 120000)).length === reached, (await blocks(page)).length);
      await survives(page, tools, `${reached} blocks`, (now) => now.length >= reached, record);
      writeFileSync(join(tools.out, "large.json"), JSON.stringify(record));
      console.log(JSON.stringify(record));
    },
  },

  "large-assets": {
    async run(page, tools) {
      const record = {};
      await clearNote(page);
      const started = Date.now();
      let bytes = 0;
      await deliver(page, "drop", { files: [{ name: "photo.png", type: "image/png", base64: noise(520, 1) }] }, await spot(page, 0.5, 0.5));
      tools.check("a picture of about 1 MB can be added", (await until(page, (now) => now.length === 1, 30000)).length === 1, (await blocks(page)).length);
      tools.expect(/OwnershipLimit/);
      await page.reload({ waitUntil: "domcontentloaded" });
      await ready(page);
      await clearNote(page);
      for (let index = 0; index < 24; index += 1) {
        const base64 = noise(110, index);
        bytes += (base64.length * 3) / 4;
        const had = (await blocks(page)).length;
        await deliver(page, "drop", { files: [{ name: `noise-${index}.png`, type: "image/png", base64 }] }, await spot(page, 0.1 + (index % 6) * 0.14, 0.15 + Math.floor(index / 6) * 0.2));
        if ((await until(page, (now) => now.length > had, 30000)).length === had) break;
        await settled(page, 500);
      }
      tools.check("24 pictures of about 49 KB arrive", (await blocks(page)).length === 24, { blocks: (await blocks(page)).length, megabytes: (bytes / 1e6).toFixed(2) });
      record.bytes = bytes;
      record.dropMs = Date.now() - started;
      await survives(page, tools, "1 MB of assets", (now) => now.length >= 24, record);
      writeFileSync(join(tools.out, "large.json"), JSON.stringify(record));
      console.log(JSON.stringify(record));
    },
  },
};
