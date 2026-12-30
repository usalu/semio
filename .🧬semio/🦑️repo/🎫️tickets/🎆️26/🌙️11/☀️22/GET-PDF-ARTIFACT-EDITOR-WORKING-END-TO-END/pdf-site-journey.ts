import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { gzipSync } from "node:zlib";
import { awaitBeacon, chromium, dismissIntroduction, fixture, firstPaperBounds, labels, out, pdfText, reload, runSteps, session, titleInFile, verdicts } from "./journey-kit.ts";

/** 🌐️ Proves the built static site served by `python3 -u -m http.server 6262 --bind 127.0.0.1 -d <ticket>/🗑️generated/site 2> <ticket>/🗑️generated/site-server.log`:
 * boot, new document, save, open a real PDF with a painted page, no console fault and no refused request, in English and German; records the first load.
 * 🏁 Set `PDF_PANE_URL`, `PDF_STATIC_SITE`, `PDF_STATIC_SITE_LOG`, and `PDF_JOURNEY_OUT` for the served build.
 * @see ./STATIC-SITE-2026-12-24.md */

const generated = join(import.meta.dir, "🗑️generated");
const site = resolve(process.env.PDF_STATIC_SITE ?? join(generated, "site"));
const log = resolve(process.env.PDF_STATIC_SITE_LOG ?? join(generated, "site-server.log"));
const origin = process.env.PDF_PANE_URL;
if (!origin) throw new Error("PDF_PANE_URL must identify the static server");
const logSize = () => readFileSync(log, "utf8").length;
const requests = (offset: number) => [...readFileSync(log, "utf8").slice(offset).matchAll(/"(GET|HEAD) (\S+) HTTP\/[\d.]+" (\d{3})/gu)].map(match => ({ method: match[1], path: decodeURIComponent(new URL(match[2]!, origin).pathname), status: Number(match[3]) }));
const isCore = (name: string) => /\.core\d*\.wasm(?:\.gz\.bin)?$/u.test(name);
const transfer = (paths: readonly string[]) => [...new Set(paths)].map(path => {
  const name = path === "/" ? "index.html" : path.slice(1), bytes = readFileSync(join(site, name));
  return { name, size: bytes.byteLength, gzipped: /\.(?:gz\.bin|woff2|png)$/u.test(name) ? bytes.byteLength : gzipSync(bytes, { level: 6 }).byteLength };
});

async function visit(browser: import("playwright").Browser, language: "en" | "de") {
  const cursor = logSize(), started = Date.now();
  const pane = await session(browser, language === "en" ? "en-US" : "de-DE", "site");
  try {
    const bootMs = Date.now() - started;
    const painted = async () => {
      for (const deadline = Date.now() + 60_000; ; await pane.page.waitForTimeout(500)) {
        const bounds = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(firstPaperBounds).catch(() => null);
        if (bounds || Date.now() > deadline) return bounds;
      }
    };
    const fresh = await painted();
    const load = transfer(requests(cursor).filter(row => row.method === "GET" && row.status === 200).map(row => row.path));
    const isolation = await pane.page.evaluate(() => ({ isolated: crossOriginIsolated, shared: typeof SharedArrayBuffer }));
    await pane.shot(`${language}-1-boot`);
    verdicts.push({ step: `${language}: the window title is the page title, not the app's label`, pass: await pane.page.title() === "semio PDF", evidence: { title: await pane.page.title() } });
    const head = await pane.page.evaluate(() => ({ lang: document.documentElement.lang, links: [...document.querySelectorAll('meta[property^="og:"],meta[name^="twitter:"],link[rel="canonical"]')].map(element => element.outerHTML) }));
    verdicts.push({ step: `${language}: the document declares the reader's language and no link preview names a domain`, pass: head.lang.startsWith(language) && !head.links.some(tag => /https?:/u.test(tag)), evidence: head });
    verdicts.push({ step: `${language}: boots on the static server and paints the new document's page`, pass: fresh !== null, evidence: { bootMs, title: await pane.page.title(), isolation, paper: fresh, files: load.length, bytes: load.reduce((sum, row) => sum + row.size, 0), gzippedBytes: load.reduce((sum, row) => sum + row.gzipped, 0), largest: load.sort((left, right) => right.gzipped - left.gzipped).slice(0, 8) } });
    const title = language === "en" ? "Edited in English" : "Geändert auf Deutsch", body = language === "en" ? "Hello World" : "Hallo Welt";
    await pane.setTitle(language, title);
    const inserted = await pane.insertText(body);
    await pane.shot(`${language}-2-inserted`);
    const saved = await pane.save(`${language}-new.pdf`), content = pdfText(saved.bytes);
    verdicts.push({ step: `${language}: new document takes a title and text and saves a PDF 1.7`, pass: content.startsWith("%PDF-1.7") && titleInFile(content, title) && inserted.visible, evidence: { inserted, bytes: saved.bytes.byteLength } });
    await pane.page.waitForTimeout(3000);
    const beforeReload = logSize();
    await reload(pane.page);
    const restored = await pane.shows(body);
    await pane.showTab("pdf.object");
    const titleAfter = await pane.titleValue(language);
    await pane.shot(`${language}-2b-reloaded`);
    const again = requests(beforeReload);
    const resent = transfer(again.filter(row => row.method === "GET" && row.status === 200).map(row => row.path));
    verdicts.push({ step: `${language}: what a second visit transfers again`, pass: true, evidence: { requests: again.length, unchanged: again.filter(row => row.status === 304).length, resentFiles: resent.length, resentGzippedBytes: resent.reduce((sum, row) => sum + row.gzipped, 0), resent: resent.slice(0, 10).map(row => row.name) } });
    verdicts.push({ step: `${language}: the edited document is still there after a reload`, pass: restored && titleAfter === title, evidence: { restored, titleAfter } });
    const opened = await pane.open(fixture);
    const rows = language === "en" ? "Page 1 / 2" : "Seite 1 / 2";
    const listed = await pane.shows(rows), paper = await painted();
    await pane.shot(`${language}-3-opened`);
    verdicts.push({ step: `${language}: opens a two-page PDF and paints the page`, pass: opened.notice?.startsWith("shell.documentTransfer.file-opened|") === true && listed && paper !== null, evidence: { notice: opened.notice, paper, save: labels[language].save } });
    verdicts.push({ step: `${language}: the window title names the opened document`, pass: await pane.page.title() === "2️⃣two-pages.pdf · semio PDF", evidence: { title: await pane.page.title() } });
    await pane.page.waitForTimeout(3000);
    const refused = requests(cursor).filter(row => row.status >= 400);
    const backend = requests(cursor).filter(row => /\/(?:semio-backbone|semio-blob|_semio)\b/u.test(row.path));
    verdicts.push({ step: `${language}: no request for a backend reaches the static server`, pass: backend.length === 0, evidence: { backend: backend.slice(0, 20) } });
    verdicts.push({ step: `${language}: no console fault and no refused request`, pass: pane.faults.length === 0 && refused.length === 0, evidence: { faults: pane.faults.slice(0, 20), refused: refused.slice(0, 20), requests: requests(cursor).length } });
  } finally {
    writeFileSync(join(out, `${language}-site-requests.json`), JSON.stringify(requests(cursor)));
    await pane.close();
  }
}

/** 🔁️ A returning visitor: the same browser profile (disk cache) opens the site twice. */
async function repeatVisit() {
  const profile = mkdtempSync(join(out, "site-profile-"));
  try {
    const context = await chromium.launchPersistentContext(profile, { locale: "en-US" });
    try {
      let page = context.pages()[0] ?? await context.newPage();
      for (const navigation of ["first visit", "reload", "returning visit"]) {
        const before = logSize(), started = Date.now();
        if (navigation === "reload") await page.reload();
        else {
          if (navigation === "returning visit") { await page.close(); page = await context.newPage(); }
          await page.goto(origin!);
        }
        const beacon = await awaitBeacon(page, Date.now() + 240_000);
        await dismissIntroduction(page);
        await page.waitForTimeout(3000);
        const rows = requests(before);
        const sent = transfer(rows.filter(row => row.method === "GET" && row.status === 200).map(row => row.path));
        const fetchedCore = sent.some(row => isCore(row.name));
        verdicts.push({ step: `${navigation} in a persistent profile uses the expected core cache`, pass: beacon?.startsWith("ready") === true && fetchedCore === (navigation === "first visit"), evidence: { beacon, readyMs: Date.now() - started, requests: rows.length, unchanged: rows.filter(row => row.status === 304).length, files: sent.length, gzippedBytes: sent.reduce((sum, row) => sum + row.gzipped, 0), sent: sent.map(row => row.name).slice(0, 12), fetchedCore } });
      }
    } finally { await context.close(); }
  } finally { rmSync(profile, { recursive: true, force: true }); }
}

await runSteps(["en", "de", "again"], { en: browser => visit(browser, "en"), de: browser => visit(browser, "de"), again: repeatVisit });
for (const verdict of verdicts) console.log(verdict.pass ? "PASS" : "FAIL", verdict.step, JSON.stringify(verdict.evidence).slice(0, 2500));
