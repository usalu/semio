import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { installWideHopProbe, snapshotWideHops } from "./wide-hop-probe.ts";
import { fixtures, out, rawStorage, reload, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";

/** 🪢️ One edit with about 200 operations (page numbers on 200 pages writes one change per page), then a reload: the document must come back with every number; if it does not, it is opened from the recent list. With the stored record sizes.
 * Usage: `PDF_PANE_URL=<static site> PDF_JOURNEY_OUT=<name> repo <this file>` from the repo root.
 * @see ./history-records.py */
type Pane = Awaited<ReturnType<typeof session>>;
const unstamped = process.env.PDF_WIDE_UNSTAMPED === "1";
const pageCount = Number(process.env.PDF_WIDE_CONTROL_COUNT ?? "200");
if (!Number.isSafeInteger(pageCount) || pageCount < 2 || pageCount > 200 || (pageCount !== 200 && !unstamped)) throw new RangeError("Invalid wide journey page count");
const folder = join(fixtures, "wide-edit"), path = join(folder, `pages-${pageCount}.pdf`);
const run = (args: string[]) => { const done = Bun.spawnSync([...python, ...args], { stdout: "pipe", stderr: "pipe" }); return { ok: done.exitCode === 0, output: done.stdout.toString().trim(), error: done.stderr.toString().slice(-400) }; };
if (!await Bun.file(path).exists()) {
  const built = run(["-c", "import sys,pathlib,pymupdf\nf=pathlib.Path(sys.argv[1]);f.parent.mkdir(parents=True,exist_ok=True)\nd=pymupdf.open()\nfor i in range(int(sys.argv[2])):\n  p=d.new_page(width=612,height=792);p.insert_text((72,100),f'Sheet {i+1}',fontsize=18)\nd.save(str(f),deflate=True)", path, String(pageCount)]);
  if (!built.ok) throw new Error(built.error);
}
const numbered = (file: string) => {
  const done = run([join(import.meta.dir, "wide-save-readers.py"), file, unstamped ? "plain" : "numbered", String(pageCount)]);
  return done.ok ? { ok: true, verified: JSON.parse(done.output) } : { ok: false, output: done.error };
};
async function save(pane: Pane, name: string) {
  const started = performance.now();
  let download;
  try {
    download = await pane.save(name, 240_000);
  } catch (error) {
    return { ok: false, elapsedMs: Math.round(performance.now() - started), output: String(error).slice(0, 250) };
  }
  const elapsedMs = Math.round(performance.now() - started);
  return { ...numbered(download.path), elapsedMs };
}
const previewRows = async (pane: Pane) => (await pane.page.locator('[data-ui-node-key="pdf-thumbnails"] [role="treeitem"]').allTextContents())
  .flatMap(row => row.match(new RegExp(`(?:Page|Seite) \\d+ / ${pageCount}\\b`, "gu")) ?? []);
const previewImageReady = (pane: Pane) => pane.page.waitForFunction(() =>
  [...document.querySelectorAll<HTMLImageElement>('[data-ui-node-key="pdf-thumbnails"] img')]
    .some(image => image.complete && image.naturalWidth > 0 && image.naturalHeight > 0),
  undefined, { timeout: 15_000 }).then(() => true, () => false);
const view = (pane: Pane, key: string) => pane.page.evaluate(key => (document.querySelector(`[data-ui-node-key="${key}"]`)?.textContent ?? "").trim(), key);
async function stored(pane: Pane, label: string) {
  const dump = join(out, `stored-${label}.json`);
  await Bun.write(dump, JSON.stringify(await rawStorage(pane.page)));
  const counted = run([join(import.meta.dir, "history-records.py"), dump]);
  return counted.ok ? JSON.parse(counted.output) as Record<string, unknown> : { error: counted.error };
}

/** ⏱️ Records bounded changes to published progress and notices across navigation. */
async function probeProgress(pane: Pane) {
  if (process.env.PDF_WIDE_TRACE_GUEST === "1") {
    await pane.page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  }
  const started = performance.now();
  const changes: Array<{ ms: number; nodes: unknown }> = [];
  const phases: Array<{ ms: number; phase: string }> = [];
  let dropped = 0;
  await pane.page.exposeBinding("wideProgressSink", (_source, nodes: unknown) => {
    if (changes.length < 200) changes.push({ ms: Math.round(performance.now() - started), nodes });
    else { changes.splice(100, 1); changes.push({ ms: Math.round(performance.now() - started), nodes }); dropped++; }
  });
  await pane.page.addInitScript(() => {
    const host = globalThis as typeof globalThis & { wideProgressSink?: (nodes: unknown) => Promise<void>; stopWideProgress?: () => void };
    const selector = '[role="status"],[role="alert"],[data-semio-transient-notice],[role="progressbar"],[data-semio-document-load-state]';
    const attributes = ["role", "aria-label", "aria-valuenow", "aria-valuemax", "aria-valuetext", "data-semio-transient-notice", "data-semio-task-manager-progress", "data-semio-document-load-instance", "data-semio-document-load-operation", "data-semio-document-load-state"];
    let last = "", timer: ReturnType<typeof setTimeout> | undefined, stopped = false;
    const sample = () => {
      timer = undefined;
      if (stopped) return;
      const nodes = [...document.querySelectorAll(selector)].slice(0, 20).map(node => ({
        text: (node.textContent ?? "").trim().slice(0, 160),
        attributes: Object.fromEntries(attributes.flatMap(name => node.hasAttribute(name) ? [[name, node.getAttribute(name)]] : [])),
      }));
      const encoded = JSON.stringify(nodes);
      if (encoded !== last) { last = encoded; void host.wideProgressSink?.(nodes).catch(() => {}); }
    };
    const schedule = () => { if (!stopped && timer === undefined) timer = setTimeout(sample, 250); };
    const observer = new MutationObserver(schedule);
    observer.observe(document, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: attributes });
    host.stopWideProgress = () => { stopped = true; observer.disconnect(); if (timer !== undefined) clearTimeout(timer); };
    schedule();
  });
  return {
    phase: (phase: string) => phases.push({ ms: Math.round(performance.now() - started), phase }),
    finish: async () => {
      await pane.page.evaluate(() => (globalThis as typeof globalThis & { stopWideProgress?: () => void }).stopWideProgress?.()).catch(() => {});
      return { phases, changes, dropped };
    },
  };
}

async function traceContext(browser: Browser, traceSlices: boolean, traceTrees: boolean, traceArchive: boolean) {
  const focusPath = process.env.PDF_WIDE_TREE_FOCUS_SOURCE;
  const context = await browser.newContext({ locale: "en-US", acceptDownloads: true, viewport: { width: 1600, height: 1000 } });
  await context.route(url => /\/⚛️renderer-[a-zA-Z0-9_-]+\.js$/u.test(decodeURIComponent(url.pathname)), async route => {
    const response = await route.fetch();
    const source = await response.text();
    const point = "await call?.accept(result3.effects);";
    const continuationPoint = "await call?.accept(turn.effects);";
    let body = source;
    const saveObservation = process.env.PDF_WIDE_OBSERVE_SAVE_MS;
    if (saveObservation) {
      const ms = Number(saveObservation);
      const anchor = "const SAVE_SILENCE_LIMIT_MS = 75e3;";
      if (!Number.isSafeInteger(ms) || ms < 75_000 || ms > 180_000 || !body.includes(anchor)) throw new Error("Cannot extend the diagnostic Save observation");
      body = body.replace(anchor, `const SAVE_SILENCE_LIMIT_MS = ${ms};`);
    }
    const saveBurst = process.env.PDF_WIDE_OBSERVE_SAVE_BURST_MS;
    if (saveBurst) {
      const ms = Number(saveBurst);
      const anchor = "const MEDIA_EXPORT_READY_BURST_MS = 15e3;";
      if (!Number.isSafeInteger(ms) || ms < 15_000 || ms > 180_000 || !body.includes(anchor)) throw new Error("Cannot extend the diagnostic Save burst");
      body = body.replace(anchor, `const MEDIA_EXPORT_READY_BURST_MS = ${ms};`);
    }
    if (focusPath) {
      const marker = "function retainTreeWindowFocus(";
      const start = body.indexOf(marker);
      const end = body.indexOf("\n}\n", start);
      const focus = await Bun.file(focusPath).text();
      const functionStart = focus.indexOf(marker);
      if (start < 0 || end < 0 || functionStart < 0) throw new Error("Cannot locate the captured and current Tree focus behavior");
      let focusFunction = focus.slice(functionStart);
      if (process.env.PDF_WIDE_TRACE_FOCUS === "1") {
        const callback = "    if (!pending) return;";
        const mount = "    applyRovingTabindexV1(root, target);";
        const witness = `(kind, data) => {
          const samples = globalThis.__wideFocusEvents;
          if (Array.isArray(samples) && samples.length < 200) samples.push({ kind, ms: Math.round(performance.now()), ...data });
        }`;
        focusFunction = focusFunction
          .replace("  const document = root.ownerDocument;", "  const document = root.ownerDocument;\n  const witness = " + witness + ";")
          .replace(callback, "    witness('observer', { position: pending?.position, connected: root.isConnected, active: document.activeElement?.getAttribute('aria-posinset') });\n" + callback)
          .replace(mount, "    witness('target', { position: target.getAttribute('aria-posinset'), connected: target.isConnected, tabindex: target.getAttribute('tabindex') });\n" + mount)
          .replace("      observer.disconnect();", "      witness('dispose', { position: pending?.position, connected: root.isConnected });\n      observer.disconnect();");
      }
      const current = new Bun.Transpiler({ loader: "ts" }).transformSync(focusFunction);
      body = body.slice(0, start) + current + body.slice(end + 2);
    }
    if (traceSlices) {
      if (!source.includes("function settleShellFaultMessages") || !source.includes(point) || !source.includes(continuationPoint)) {
        throw new Error("Cannot locate the captured renderer's turn diagnostics");
      }
      const log = (result: string) => `
        if (${result}.effects.length) {
          const faults = settleShellFaultMessages(actorId, [${result}]);
          if (faults.length) console.info("wide-turn-fault " + JSON.stringify({ actorId, faults }));
        }
      `;
      body = body.replace(point, log("result3") + point).replace(continuationPoint, log("turn") + continuationPoint);
    }
    if (traceTrees) {
      const anchor = "    next.set(request.key, { asked, capacity, servable, anchor, firstVisible: firstVisible ?? previous, total });";
      if (!body.includes("function treeWindowServedRequestsV1(") || !body.includes(anchor)) {
        throw new Error("Cannot locate the captured renderer's tree window scheduler");
      }
      body = body.replace(anchor, `
        if (total === 200) {
          const samples = globalThis.__wideTreeAsks ??= [];
          if (samples.length === 256) samples.splice(64, 1);
          samples.push({ viewportHeight, request, container, firstVisible, lastVisible, asked, capacity, servable, anchor, known: known?.asked });
        }
      ` + anchor);
    }
    if (traceArchive) {
      const anchor = "      const status2 = frame2.DocumentArchiveLoad.status;";
      if (!body.includes(anchor)) throw new Error("Cannot locate the captured renderer's archive status");
      body = body.replace(anchor, anchor + `
        const samples = globalThis.__wideArchiveStatus ??= [];
        const witness = { ms: Math.round(performance.now()), operation: status2.operation.toString(), state: status2.state,
          completed: status2.completed, total: status2.total, ahead: status2.ahead, polls: 1 };
        const last = samples.at(-1);
        if (last && last.operation === witness.operation && last.state === witness.state &&
            last.completed === witness.completed && last.total === witness.total && last.ahead === witness.ahead) {
          last.polls++;
          last.lastMs = witness.ms;
        } else {
          if (samples.length === 256) samples.splice(64, 1);
          samples.push(witness);
        }
      `);
    }
    await route.fulfill({ response, body });
  });
  return context;
}

/** 📏️ Captures actual virtual rows and the scroll carrier at each boundary. */
const thumbnailGeometry = (pane: Pane, scrollToEnd = false) => pane.page.locator('[data-ui-node-key="pdf-thumbnails"]').first().evaluate((root, scrollToEnd) => {
  const owner = root.querySelector<HTMLElement>('[data-tree-window-path]');
  const frame = (node: Element) => {
    const rect = node.getBoundingClientRect();
    return { top: Math.round(rect.top), bottom: Math.round(rect.bottom), height: Math.round(rect.height) };
  };
  if (!owner) return { scrolled: false };
  const chain: HTMLElement[] = [];
  for (let node: HTMLElement | null = owner; node; node = node.parentElement) chain.push(node);
  const viewport = chain.find(node => {
    const { overflowX, overflowY } = getComputedStyle(node);
    return node.scrollHeight - node.clientHeight > 1 && (node.dataset.slot === "scroll-area" || [overflowX, overflowY].some(value => /^(?:auto|scroll|overlay)$/u.test(value)));
  });
  if (scrollToEnd) viewport?.scrollTo({ top: viewport.scrollHeight });
  return {
    scrolled: scrollToEnd && viewport !== undefined,
    active: document.activeElement?.getAttribute("aria-posinset"),
    window: Object.fromEntries([...owner.attributes].filter(attribute => attribute.name.startsWith("data-tree-window")).map(attribute => [attribute.name, attribute.value])),
    rows: [...owner.querySelectorAll<HTMLElement>("[data-tree-window-row]")].filter(row => row.closest("[data-tree-window-path]") === owner)
      .map(row => ({ position: row.getAttribute("aria-posinset"), ...frame(row) })),
    spacers: [...owner.querySelectorAll<HTMLElement>("[data-tree-window-spacer]")]
      .map(row => ({ edge: row.dataset.treeWindowSpacer, rows: row.dataset.treeWindowRows, ...frame(row) })),
    ancestors: chain.map(node => {
      const { overflowX, overflowY, maxHeight } = getComputedStyle(node);
      return { tag: node.tagName, slot: node.dataset.slot, overflowX, overflowY, maxHeight, cap: node.dataset.treeViewportCap, scrollTop: Math.round(node.scrollTop), clientHeight: node.clientHeight, scrollHeight: node.scrollHeight, ...frame(node) };
    }),
  };
}, scrollToEnd);

/** ⌨️ Checks that the virtual Pages strip reaches each keyboard edge and its last row by scrolling. */
async function probeThumbnailEdges(pane: Pane) {
  const selector = '[data-ui-node-key="pdf-thumbnails"] [data-tree-window-row]';
  const first = pane.page.locator(selector + '[aria-posinset="1"]').first();
  const last = pane.page.locator(selector + '[aria-posinset="200"]').first();
  const focused = (position: string) => pane.page.waitForFunction(
    ({ selector, position }) => document.activeElement?.matches(selector + '[aria-posinset="' + position + '"]'),
    { selector, position },
    { timeout: 12_000 },
  ).then(() => true, () => false);
  if (process.env.PDF_WIDE_TRACE_FOCUS === "1") {
    await pane.page.evaluate(() => {
      const samples: Record<string, unknown>[] = [];
      const describe = (target: EventTarget | null) => {
        if (!(target instanceof HTMLElement)) return null;
        const row = target.closest("[data-tree-window-row]");
        return { tag: target.tagName, role: target.getAttribute("role"), slot: target.dataset.slot,
          key: target.dataset.uiNodeKey, position: target.getAttribute("aria-posinset"), tabIndex: target.tabIndex,
          row: row?.getAttribute("aria-posinset"), rowTabIndex: row?.getAttribute("tabindex"), connected: target.isConnected };
      };
      const host = globalThis as typeof globalThis & { __wideFocusEvents?: unknown };
      host.__wideFocusEvents = samples;
      for (const type of ["focusin", "focusout", "keydown", "keyup"]) {
        document.addEventListener(type, event => {
          if (samples.length < 200) samples.push({ ms: Math.round(performance.now()), type, key: event instanceof KeyboardEvent ? event.key : undefined,
            target: describe(event.target), active: describe(document.activeElement),
            related: event instanceof FocusEvent ? describe(event.relatedTarget) : undefined });
        }, true);
      }
    });
  }
  const initialGeometry = await thumbnailGeometry(pane);
  await first.press("End", { timeout: 12_000 });
  const keyboardEnd = await focused("200");
  const afterEnd = await previewRows(pane);
  const endGeometry = await thumbnailGeometry(pane);
  const heading = pane.page.locator('[data-ui-node-key="pdf-thumbnails"] [data-slot="tree-section-row"][role="treeitem"]').first();
  if (keyboardEnd) await last.press("Home", { timeout: 12_000 });
  const keyboardHome = keyboardEnd && await heading.evaluate(node => document.activeElement === node
    && /\b(?:pages|seiten)\b/iu.test(node.getAttribute("aria-label") ?? node.textContent ?? "")).catch(() => false);
  const homeGeometry = await thumbnailGeometry(pane);
  const headMounted = keyboardHome && await first.waitFor({ state: "visible", timeout: 12_000 }).then(() => true, () => false);
  if (headMounted) await pane.page.keyboard.press("ArrowRight");
  const keyboardFirst = headMounted && await focused("1");
  const scrollRequest = await thumbnailGeometry(pane, true);
  const scrolled = scrollRequest.scrolled;
  const scrollEnd = scrolled && await last.waitFor({ state: "visible", timeout: 12_000 }).then(() => true, () => false);
  if (process.env.PDF_WIDE_TRACE_FOCUS === "1") {
    const events = await pane.page.evaluate(() => (globalThis as typeof globalThis & { __wideFocusEvents?: unknown }).__wideFocusEvents ?? null);
    await Bun.write(join(out, "focus-events.json"), JSON.stringify(events, null, 2));
  }
  return { keyboardEnd, keyboardHome, keyboardFirst, scrollEnd, scrollPaneFound: scrolled, afterEnd, afterScroll: await previewRows(pane),
    initialGeometry, endGeometry, homeGeometry, scrollRequest, scrollGeometry: await thumbnailGeometry(pane) };
}

async function wide(browser: Browser) {
  const traceSlices = process.env.PDF_WIDE_TRACE_SLICES === "1";
  const traceTrees = process.env.PDF_WIDE_TREE_EDGES === "1" && process.env.PDF_WIDE_TRACE_TREE !== "0";
  const traceArchive = process.env.PDF_WIDE_TRACE_ARCHIVE === "1";
  const context = traceSlices || traceTrees || traceArchive || process.env.PDF_WIDE_TREE_FOCUS_SOURCE || process.env.PDF_WIDE_OBSERVE_SAVE_MS || process.env.PDF_WIDE_OBSERVE_SAVE_BURST_MS ? await traceContext(browser, traceSlices, traceTrees, traceArchive) : undefined;
  const pane = await session(browser, "en-US", "wide-edit", undefined, { context });
  const report: Record<string, unknown> = {};
  let pass = false;
  let progress: Awaited<ReturnType<typeof probeProgress>> | undefined;
  const traceHops = process.env.PDF_WIDE_TRACE_HOPS === "1";
  let capturedReloadHops = false;
  try {
    const openStarted = performance.now();
    const opened = await pane.open(path, 300_000);
    report.openMs = Math.round(performance.now() - openStarted);
    report.pageCount = pageCount;
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(8000);
    if (process.env.PDF_WIDE_PREFLIGHT === "1") {
      await pane.showTab("pdf.thumbnails");
      report.previewRowsBeforeReload = await previewRows(pane);
      report.openDocument = await view(pane, "pdf-view-page-count");
      pass = typeof report.openDocument === "string" && report.openDocument.endsWith(` ${pageCount}`) && (report.previewRowsBeforeReload as string[]).length > 0;
      if (process.env.PDF_WIDE_TREE_EDGES === "1") {
        const edges = await probeThumbnailEdges(pane);
        report.thumbnailEdges = edges;
        const imagePreview = await previewImageReady(pane);
        report.imagePreview = imagePreview;
        pass &&= edges.keyboardEnd && edges.keyboardHome && edges.keyboardFirst && edges.scrollEnd && imagePreview;
      }
      return;
    }
    report.storedBefore = await stored(pane, "before");
    const stampStarted = performance.now();
    if (!unstamped) await (await uiControl(pane.page, "pdf-view-stamp-numbers")).click();
    const counted = unstamped || await pane.shows("Stamped pages: 200", 180_000);
    report.unstamped = unstamped;
    report.stampMs = Math.round(performance.now() - stampStarted);
    await pane.page.waitForTimeout(20_000);
    report.storedAfter = await stored(pane, "after");
    report.stamped = counted;
    report.fileBeforeReload = await save(pane, "wide-before-reload.pdf");
    report.previewRowsBeforeReload = await previewRows(pane);
    await pane.page.waitForTimeout(10_000);
    if (traceHops) await installWideHopProbe(pane.page);
    progress = await probeProgress(pane);
    progress.phase("reload-start");
    const started = performance.now();
    await reload(pane.page);
    progress.phase("reload-navigation-complete");
    const lost = async () => (await pane.notices()).some(line => line.startsWith("browser-documents.reopen-failed|") || line.startsWith("shell.documentTransfer.folder-detached|"));
    let pages = await view(pane, "pdf-view-page-count");
    while (!pages.endsWith(` ${pageCount}`) && !await lost() && performance.now() - started < 240_000) { await pane.page.waitForTimeout(500); pages = await view(pane, "pdf-view-page-count"); }
    report.openAfterReloadMs = Math.round(performance.now() - started);
    report.reopened = pages.endsWith(` ${pageCount}`);
    progress.phase(report.reopened ? "document-reopened" : "document-reopen-ended");
    if (traceArchive) {
      const states = await pane.page.evaluate(() => (globalThis as typeof globalThis & { __wideArchiveStatus?: unknown }).__wideArchiveStatus ?? null);
      await Bun.write(join(out, "archive-status.json"), JSON.stringify(states, null, 2));
    }
    if (traceHops) {
      await Bun.write(join(out, "reload-hop-summary.json"), JSON.stringify(await snapshotWideHops(pane.page), null, 2));
      capturedReloadHops = true;
    }
    await pane.shot("wide-after-reload");
    report.previewRowsAfterReload = await previewRows(pane);
    progress.phase("post-reload-save-start");
    report.fileAfterReload = report.reopened ? await save(pane, "wide-after-reload.pdf") : { ok: false, output: "not reopened" };
    progress.phase("post-reload-save-end");
    report.progress = await progress.finish();
    progress = undefined;
    if (!report.reopened) {
      const band = pane.page.locator("[data-semio-recent-documents]");
      const listed = await band.locator("select option").allTextContents().catch(() => [] as string[]);
      const wanted = listed.find(option => option.includes("pages-200"));
      let fromList = false;
      if (wanted) {
        await band.locator("select").selectOption({ label: wanted });
        await band.getByRole("button", { name: "Open", exact: true }).click();
        for (const deadline = Date.now() + 90_000; !fromList && Date.now() < deadline; await pane.page.waitForTimeout(500)) fromList = (await view(pane, "pdf-view-page-count")).endsWith(" 200");
      }
      report.fromRecentList = { listed, opened: fromList, notices: (await pane.notices()).slice(-3) };
    }
    pass = counted && (report.fileBeforeReload as { ok: boolean }).ok && report.reopened === true && (report.fileAfterReload as { ok: boolean }).ok;
  } catch (error) {
    report.error = String(error).slice(0, 300);
  } finally {
    if (progress) report.progress = await progress.finish();
    if (traceHops) {
      if (!capturedReloadHops) await Bun.write(join(out, "reload-hop-summary.json"), JSON.stringify(await snapshotWideHops(pane.page).catch(() => []), null, 2));
      const hops = await pane.page.evaluate(() => performance.getEntriesByType("measure")
        .filter(entry => /^(?:semio\.hop\.)(?:refresh\.turn|turn\.accept|patch\.install|worker\.guest)$/u.test(entry.name))
        .slice(-240)
        .map(entry => ({ name: entry.name, ms: entry.startTime, duration: entry.duration, detail: (entry as PerformanceMeasure).detail }))).catch(() => []);
      await Bun.write(join(out, "readback-hops.json"), JSON.stringify(hops, null, 2));
      const exports = await pane.page.evaluate(() => performance.getEntriesByName("semio.media.export.poll", "measure")
        .slice(-240)
        .map(entry => ({ ms: entry.startTime, duration: entry.duration, detail: (entry as PerformanceMeasure).detail }))).catch(() => []);
      await Bun.write(join(out, "export-progress.json"), JSON.stringify(exports, null, 2));
    }
    if (traceTrees) {
      const samples = await pane.page.evaluate(() => (globalThis as typeof globalThis & { __wideTreeAsks?: unknown[] }).__wideTreeAsks ?? []).catch(() => []);
      await Bun.write(join(out, "tree-asks.json"), JSON.stringify(samples, null, 2));
    }
    report.notices ??= (await pane.notices().catch(() => [] as string[])).slice(-4);
    report.faults = pane.faults.filter(fault => !/DEBUGREFUSE/u.test(fault)).slice(-6).map(fault => fault.slice(0, 1800));
    const previewFaults = pane.faults.filter(fault => /pdf\.thumbnails.*(?:bytes|max_bytes)|(?:bytes|max_bytes).*pdf\.thumbnails/u.test(fault));
    const before = report.previewRowsBeforeReload as string[] | undefined;
    const after = report.previewRowsAfterReload as string[] | undefined;
    if (process.env.PDF_WIDE_PREFLIGHT === "1") {
      verdicts.push({ step: "opening a 200-page PDF keeps the document and its Pages tab active", pass: pass && previewFaults.length === 0, evidence: report });
    } else {
      verdicts.push({ step: "thumbnail navigation stays available on the 200-page document", pass: Boolean(before?.length && after?.length && previewFaults.length === 0), evidence: { before, after, previewFaults } });
      verdicts.push({ step: unstamped ? `an unedited ${pageCount}-page document reopens and exports after reload` : "one edit with 200 operations: the document comes back after a reload", pass, evidence: report });
    }
    console.log(`TIMING wide-edit ${JSON.stringify(report)}`);
    await pane.context.close();
  }
}

await runSteps(["wide"], { wide });
