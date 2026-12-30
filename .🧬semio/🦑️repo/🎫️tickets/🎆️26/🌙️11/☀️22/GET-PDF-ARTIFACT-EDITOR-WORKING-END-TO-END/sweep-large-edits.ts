import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, reload, reveal, runSteps, session, storedSizes, uiControl, verdicts } from "./journey-kit.ts";

/** 🐘️ Do edits above 256 KiB survive a reload of a document stored only in the browser: a 1 MB attachment, a merged 5 MB PDF, one object moved on a page with 200 KB of content, a 590 KB TrueType font. Per edit: visible, notices, in the file saved before the reload, on screen and in the file saved after it, and whether a further small edit is taken.
 * Usage: `PDF_PANE_URL=<static site> PDF_JOURNEY_OUT=<name> repo <this file> [attach merge move font]` from the repo root.
 * @see ./large-edit-oracle.py */
type Pane = Awaited<ReturnType<typeof session>>;
const folder = join(fixtures, "large-edit");
const base = join(fixtures, "batch2", "tools.pdf");
const fontFile = process.env.PDF_LARGE_FONT ?? "/System/Library/Fonts/Supplemental/Courier New Italic.ttf";
const oracle = (...args: string[]) => { const run = Bun.spawnSync([...python, join(import.meta.dir, "large-edit-oracle.py"), ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: run.exitCode === 0, output: `${run.stdout}${run.stderr}`.trim().slice(-300) }; };
if (!await Bun.file(join(folder, "content-200kb.pdf")).exists()) {
  const built = oracle("fixtures", folder);
  if (!built.ok) throw new Error(`fixtures failed: ${built.output}`);
}
const pause = (pane: Pane, ms = 4000) => pane.page.waitForTimeout(ms);
const save = (pane: Pane, name: string) => pane.save(name, 240_000).then(file => ({ path: file.path, bytes: file.bytes.byteLength, error: "" }), error => ({ path: "", bytes: 0, error: String(error).slice(0, 250) }));
const hash = async (pane: Pane) => JSON.stringify(await pane.canvasHash());
const viewText = (pane: Pane, key: string) => pane.page.evaluate(key => (document.querySelector(`[data-ui-node-key="${key}"]`)?.textContent ?? "").trim(), key);
/** 🟦️ Left and top of the blue square on the page canvas, in canvas pixels. */
const blue = (pane: Pane) => pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
  const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
  const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
  let x0 = 1e9, y0 = 1e9, x1 = -1, y1 = -1;
  for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
    const i = (y * canvas.width + x) * 4;
    if (data[i]! < 20 && data[i + 1]! < 20 && data[i + 2]! > 240) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); }
  }
  const scale = rect.width / canvas.width;
  return x1 < 0 ? null : { x: x0, y: y0, centre: { x: rect.left + (x0 + x1) / 2 * scale, y: rect.top + (y0 + y1) / 2 * scale }, scale };
});

const INCOMPLETE = /plugin\.document-load\.incomplete|archive parent pair must hold/u;
/** ✍️ Logs every write to IndexedDB, in the page and in its workers, by prefixing the served scripts that name the database. */
async function traceWrites(pane: Pane) {
  await pane.context.route("**/*.js", async route => {
    const response = await route.fetch(), body = await response.text();
    if (!body.includes("semio.backbone")) return route.fulfill({ response });
    await route.fulfill({ response, body: `for (const method of ["put", "add", "delete"]) { const original = IDBObjectStore.prototype[method]; IDBObjectStore.prototype[method] = function (value, key) { const size = v => v == null ? 0 : v.byteLength !== undefined ? v.byteLength : typeof v === "string" ? v.length : typeof v === "object" ? Object.values(v).reduce((sum, entry) => sum + size(entry), 0) : 8; console.log("[idb-write]", method, this.name, String(method === "delete" ? value : key).replace(/\\u0000/g, " ").slice(-60), method === "delete" ? 0 : size(value), Date.now()); return original.apply(this, arguments); }; }\n${body}` });
  });
}

type Case = Readonly<{
  open: string;
  edit: (pane: Pane) => Promise<Record<string, unknown>>;
  onScreen: (pane: Pane) => Promise<unknown>;
  file: (path: string) => { ok: boolean; output: string };
}>;

const CASES: Record<string, Case> = {
  untouched: {
    open: join(folder, "content-200kb.pdf"),
    edit: async () => ({}),
    onScreen: async pane => (await blue(pane)) !== null,
    file: path => oracle("square", path),
  },
  attach: {
    open: base,
    edit: async pane => {
      await pane.showTab("pdf.attachments");
      const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), uiControl(pane.page, "pdf-attachments-add").then(control => control.click())]);
      await chooser.setFiles(join(folder, "attachment-1mb.bin"));
      return {};
    },
    onScreen: async pane => { await pane.showTab("pdf.attachments"); return (await pane.page.locator('[id="pdf.attachments"]').first().innerText()).includes("attachment-1mb"); },
    file: path => oracle("attached", path, join(folder, "attachment-1mb.bin")),
  },
  merge: {
    open: base,
    edit: async pane => {
      const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.act("merge-pick", { page: "5", extra: "" })]);
      await chooser.setFiles(join(folder, "merge-5mb.pdf"));
      return {};
    },
    onScreen: async pane => (await viewText(pane, "pdf-view-page-count")).endsWith(" 9"),
    file: path => oracle("merged", path, "9"),
  },
  move: {
    open: join(folder, "content-200kb.pdf"),
    edit: async pane => {
      const before = await blue(pane);
      if (!before) throw new Error("the blue square is not painted");
      await pane.page.mouse.move(before.centre.x, before.centre.y);
      await pane.page.mouse.down();
      await pane.page.mouse.move(before.centre.x + 200, before.centre.y + 120, { steps: 12 });
      await pane.page.mouse.up();
      await pause(pane, 6000);
      const after = await blue(pane);
      return { squareBefore: [before.x, before.y], squareAfter: after ? [after.x, after.y] : null };
    },
    onScreen: async pane => { const at = await blue(pane); return at !== null && at.x > 0 && Math.round(at.x * at.scale) > 0 ? [at.x, at.y] : false; },
    file: path => { const read = oracle("square", path); const rect = JSON.parse(read.ok ? read.output : "[]") as number[]; return { ok: rect.length === 4 && rect[0]! > 120 && rect[1]! > 100, output: `blue square at ${read.output} (was 60,60)` }; },
  },
  font: {
    open: base,
    edit: async pane => {
      const words = await Bun.file(join(fixtures, "batch2", "words.json")).json() as Record<string, number[]>;
      const marker = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
        const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
        const { data } = canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
        let x0 = 1e9, y0 = 1e9, x1 = -1;
        for (let y = 0; y < canvas.height; y++) for (let x = 0; x < canvas.width; x++) {
          const i = (y * canvas.width + x) * 4;
          if (data[i]! > 240 && data[i + 1]! < 20 && data[i + 2]! < 20) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x + 1); }
        }
        const scale = rect.width / canvas.width;
        return { left: rect.left + x0 * scale, top: rect.top + y0 * scale, zoom: (x1 - x0) * scale / 80 };
      });
      const quick = words.quick!;
      await pane.page.mouse.click(marker.left + ((quick[0]! + quick[2]!) / 2 - 40) * marker.zoom, marker.top + ((quick[1]! + quick[3]!) / 2 - 40) * marker.zoom);
      await pause(pane, 2000);
      await pane.showTab("pdf.object");
      if (!await reveal(pane.page, "pdf.object", '[data-ui-node-key="pdf-object-font-file"], [id$="/pdf-object-font-file"]')) throw new Error("the selected text offers no font file button");
      const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), uiControl(pane.page, "pdf-object-font-file").then(control => control.click())]);
      await chooser.setFiles(fontFile);
      return {};
    },
    onScreen: hash,
    file: path => oracle("font", path),
  },
};

for (const kib of [40, 100, 200, 300, 380]) {
  const file = join(folder, `attachment-${kib}kb.bin`);
  if (!await Bun.file(file).exists()) {
    const noise = new Uint8Array(kib * 1024);
    for (let at = 0; at < noise.length; at += 65_536) crypto.getRandomValues(noise.subarray(at, Math.min(noise.length, at + 65_536)));
    await Bun.write(file, noise);
  }
  CASES[`attach-${kib}kb`] = {
    ...CASES.attach!,
    edit: async pane => {
      await pane.showTab("pdf.attachments");
      const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), uiControl(pane.page, "pdf-attachments-add").then(control => control.click())]);
      await chooser.setFiles(file);
      return {};
    },
    onScreen: async pane => { await pane.showTab("pdf.attachments"); return (await pane.page.locator('[id="pdf.attachments"]').first().innerText()).includes(`attachment-${kib}kb`); },
    file: path => oracle("attached", path, file),
  };
}

async function large(browser: Browser, name: string, waitSeconds = 35) {
  const { open, edit, onScreen, file } = CASES[name]!;
  const pane = await session(browser, "en-US", `large-${name}`);
  const report: Record<string, unknown> = { waitBeforeReloadSeconds: waitSeconds };
  const writes: string[] = [], incomplete: string[] = [];
  pane.page.on("console", message => {
    const text = message.text();
    if (text.startsWith("[idb-write]")) writes.push(text.slice(12));
    if (INCOMPLETE.test(text)) incomplete.push(text.slice(0, 300));
  });
  let editedAt = 0;
  try {
    await traceWrites(pane);
    await reload(pane.page);
    const opened = await pane.open(open);
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pause(pane);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pause(pane);
    const noticed = (await pane.notices()).length, painted = await hash(pane);
    Object.assign(report, await edit(pane).catch(error => ({ editError: String(error).slice(0, 300) })));
    editedAt = Date.now();
    const sizes: Record<string, unknown> = {};
    for (const seconds of [2, 10, 30]) {
      await pause(pane, editedAt + seconds * 1000 - Date.now());
      sizes[`${seconds}s`] = await storedSizes(pane.page);
    }
    report.storedBytes = sizes;
    report.noticesAfterEdit = (await pane.notices()).slice(noticed);
    report.canvasChanged = await hash(pane) !== painted;
    await pane.shot(`${name}-1-edited`);
    report.screenBefore = await onScreen(pane).catch(error => String(error).slice(0, 200));
    const before = await save(pane, `${name}-before-reload.pdf`);
    report.fileBefore = before.path ? file(before.path) : { ok: false, output: before.error };
    await pause(pane, Math.max(0, editedAt + waitSeconds * 1000 - Date.now()));
    report.storedBytesBeforeReload = await storedSizes(pane.page);
    report.writes = writes.slice(-12).map(line => line.replace(/(\d{13})$/u, at => `+${((Number(at) - editedAt) / 1000).toFixed(1)}s`));
    report.secondsFromEditToReload = Math.round((Date.now() - editedAt) / 100) / 10;
    const writesBefore = writes.length;
    await reload(pane.page);
    await pause(pane, 15_000);
    report.storedBytesAfterReload = await storedSizes(pane.page);
    report.writesAfterReload = writes.slice(writesBefore).slice(0, 8).map(line => line.replace(/(\d{13})$/u, at => `+${((Number(at) - editedAt) / 1000).toFixed(1)}s`));
    report.incomplete = incomplete.slice(0, 3);
    if (incomplete.length > 0) {
      const band = pane.page.locator("[data-semio-recent-documents]");
      const listed = await band.locator("select option").allTextContents().catch(() => [] as string[]);
      report.recentList = listed;
      if (listed.length > 0) {
        await band.getByRole("button", { name: "Open", exact: true }).click();
        await pause(pane, 15_000);
        const reopened = await save(pane, `${name}-from-list.pdf`);
        report.fromRecentList = reopened.path ? file(reopened.path) : { ok: false, output: reopened.error };
        report.recentListNotices = (await pane.notices()).slice(-3);
      }
    }
    await pane.shot(`${name}-2-reloaded`);
    report.noticesAfterReload = (await pane.notices()).slice(-4);
    report.screenAfter = await onScreen(pane).catch(error => String(error).slice(0, 200));
    const after = await save(pane, `${name}-after-reload.pdf`);
    report.fileAfter = after.path ? file(after.path) : { ok: false, output: after.error };
    await pane.showTab("pdf.object");
    const small = await pane.insertText("SMALL AFTER", "1").then(result => result.visible, error => String(error).slice(0, 200));
    await pause(pane);
    const third = await save(pane, `${name}-after-small-edit.pdf`);
    const taken = third.path ? oracle("text", third.path, "SMALL AFTER") : { ok: false, output: third.error };
    report.smallEdit = { visible: small, inFile: taken };
    report.faults = pane.faults.filter(fault => !/DEBUGREFUSE/u.test(fault)).slice(0, 5).map(fault => fault.slice(0, 260));
    await pane.shot(`${name}-3-small-edit`);
  } catch (error) {
    report.error = String(error).slice(0, 400);
  } finally {
    const fileBefore = report.fileBefore as { ok: boolean } | undefined, fileAfter = report.fileAfter as { ok: boolean } | undefined, small = report.smallEdit as { inFile: { ok: boolean } } | undefined;
    verdicts.push({ step: `large ${name} (reload ${waitSeconds} s after the edit): the edit is saved, survives a reload and the editor still takes input`, pass: fileBefore?.ok === true && fileAfter?.ok === true && small?.inFile.ok === true, evidence: report });
    console.log(`TIMING large-${name} ${JSON.stringify(report)}`);
    await pane.context.close();
  }
  if (waitSeconds < 60 && (incomplete.length > 0 || (report.fileBefore as { ok: boolean } | undefined)?.ok === true && (report.fileAfter as { ok: boolean } | undefined)?.ok !== true)) await large(browser, name, 60);
}

await runSteps(Object.keys(CASES), Object.fromEntries(Object.keys(CASES).map(name => [name, (browser: Browser) => large(browser, name)])));
