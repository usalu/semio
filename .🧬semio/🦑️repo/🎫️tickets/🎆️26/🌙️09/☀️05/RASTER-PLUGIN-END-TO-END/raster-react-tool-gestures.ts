import {writeFile} from "node:fs/promises";
import {resolve,relative,isAbsolute,sep} from "node:path";
import {instrumentWandGuest,instrumentWandTransport} from "./wand-paired-instrumentation.ts";
import {witnessWandCandidate} from "./wand-paired-witness.ts";
import assert from "node:assert/strict";
import { chromium } from "playwright";
import { dismissIntroduction } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🎛️ui.ts";

const address = process.argv[2];
assert(address, "Pass the managed Raster React address");
const paired = process.env.RASTER_WAND_PAIRED === "1";
let wandWitness: Awaited<ReturnType<typeof witnessWandCandidate>> | undefined;
let wandOutput: string | undefined;
if (paired) {
  const guest = process.env.RASTER_TEST_GUEST_PACKAGE, capture = process.env.RASTER_GUEST_BUILD_CAPTURE, output = process.env.RASTER_WAND_PAIR_OUTPUT;
  assert(guest && capture && output, "Paired Wand needs exact guest package, Cargo capture and generated output");
  const root=resolve(import.meta.dir,"🗑️generated"), local=relative(root,resolve(output));
  assert(local && local!==".." && !local.startsWith(".."+sep) && !isAbsolute(local),"Paired output must stay in ticket generated directory");
  wandOutput=resolve(output); wandWitness=await witnessWandCandidate(capture,guest);
  for (const asset of wandWitness.browserFiles) {
    const url = new URL("/" + ["🔌️plugin-modules","🖨️raster",asset.name].map(encodeURIComponent).join("/"), address);
    const response = await fetch(url);
    assert(response.ok && response.body, "The preview did not serve its witnessed guest asset " + asset.name);
    const sha = new Bun.CryptoHasher("sha256");
    for await (const chunk of response.body) sha.update(chunk);
    assert.equal(sha.digest("hex"),asset.sha256,"Preview guest asset differs from the witness");
  }
  console.log("[WAND WITNESS]",JSON.stringify(wandWitness));
}
const browser = await chromium.launch({ headless: process.env.RASTER_BROWSER_HEADED === "0", args: ["--enable-unsafe-webgpu", "--ignore-gpu-blocklist", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
try {
  const touch = process.env.RASTER_TOUCH_BUCKET === "1";
  const page = await browser.newPage({ locale: "en-US", viewport: touch ? { width: 430, height: 932 } : { width: 1600, height: 1050 }, hasTouch: touch, isMobile: touch });
  const stageMetrics = process.env.RASTER_WAND_STAGE_METRICS === "1";
  const outerMetrics = process.env.RASTER_WAND_OUTER_METRICS === "1";
  assert(!outerMetrics || stageMetrics, "Outer metrics require the guest diagnostics switch");
  const stageLines: string[] = [];
  const outerLines: string[] = [];
  if (stageMetrics && process.env.RASTER_WAND_STAGE_ISOLATED === "1") {
    await page.addInitScript(() => {
      const WorkerConstructor = globalThis.Worker;
      globalThis.Worker = new Proxy(WorkerConstructor, {
        construct(target, args, newTarget) {
          const url = new URL(String(args[0]), location.href);
          if (url.origin === location.origin && decodeURIComponent(url.pathname).endsWith("/🧵️shard/🟨️shard-worker.js")) {
            url.searchParams.set("diagnostics", "1");
            args[0] = url.href;
          }
          return Reflect.construct(target, args, newTarget);
        },
      });
    });
  } else if (stageMetrics) {
    await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
  }
  page.on("pageerror", error => console.error("Page error", error.message));
  page.on("console", message => {
    if (stageMetrics && message.text().includes("WAND_STAGE_V2")) stageLines.push(message.text());
    if (outerMetrics && message.text().includes("WAND_OUTER_V1")) outerLines.push(message.text());
    if (message.type() === "error") console.error("Browser error", message.text().includes("interactive-job.catalog-authority") ? message.text() : message.text().slice(0, 400));
  });
  const preview = new URL(address);
  const guestPackage = process.env.RASTER_TEST_GUEST_PACKAGE;
  if (guestPackage) {
    await page.route(url => url.origin === preview.origin &&
      /\/semio_hub_raster_component(?:\.js|\.core\d*\.wasm)$/.test(url.pathname), async route => {
      const file = new URL(route.request().url()).pathname.split("/").at(-1)!;
      if (paired && file.endsWith(".js")) {
        const body=instrumentWandGuest(await Bun.file(guestPackage + "/" + file).text());
        await route.fulfill({body,contentType:"text/javascript"});
      } else if (paired) await route.continue();
      else await route.fulfill({ path: guestPackage + "/" + file, contentType: file.endsWith(".js") ? "text/javascript" : "application/wasm" });
      console.log("[GUEST] Served native build output", file);
    });
  }

  if (paired) await page.route(url => decodeURIComponent(url.pathname).endsWith("/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts"), async route => {
    const response=await route.fetch(); const body=instrumentWandTransport(await response.text());
    await route.fulfill({response,body});
  });
  await page.routeWebSocket(url => url.host === preview.host && url.pathname === "/" && url.searchParams.has("token"), socket => {
    const upstream = socket.connectToServer();
    upstream.onMessage(message => {
      if (typeof message !== "string" || !/"type"\s*:\s*"(?:update|full-reload|prune)"/.test(message)) socket.send(message);
    });
  });
  if (process.env.RASTER_TRACE_SELECTION === "1" || process.env.RASTER_TRACE_CANCEL === "1" || process.env.RASTER_TRACE_LANES === "1") {
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🚚️handle-turn-drive/🟦️.ts"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const begin = /const\s+settled\s*=\s*await\s+withTypedOperationCall\(\s*actorId\s*,\s*`operation-drain#\$\{instanceId\}`/;
      const submit = /return\s+settlePluginTurn\(actorId,\s*await\s+submitTurn\(actorId,\s*\[\],\s*\{\s*lane:\s*"UserVisible",\s*activation\s*\}\)\s*,/;
      const end = /return\s*\{\s*status:\s*settled\.status,\s*nextWake:\s*settled\.nextWake\s*\};/;
      if (!begin.test(body) || !end.test(body) || !submit.test(body)) {
        const at = body.indexOf("operation-drain#");
        console.warn("Browser trace anchors unavailable", response.status(), { begin: begin.test(body), end: end.test(body), submit: submit.test(body), sample: body.slice(Math.max(0, at - 90), Math.max(0, at) + 230) });
        await route.fulfill({ response });
        return;
      }
      const sampled = body.replace(begin, snippet => "const rasterDrainStarted = performance.now(); let rasterSubmitMs = 0, rasterSettleStart = 0;\n" + snippet)
        .replace(submit, 'const rasterSubmitStarted = performance.now(); const rasterInitialTurn = await submitTurn(actorId, [], { lane: "UserVisible", activation }); rasterSubmitMs = performance.now() - rasterSubmitStarted; rasterSettleStart = performance.now(); return settlePluginTurn(actorId, rasterInitialTurn,')
        .replace(end, snippet => 'performance.measure("raster.diagnostic.operationDrain", { start: rasterDrainStarted, end: performance.now(), detail: { submitMs: rasterSubmitMs, settleMs: rasterSettleStart === 0 ? 0 : performance.now() - rasterSettleStart, effectKinds: settled.effects.filter(effect => effect.tag === "send-message").map(effect => Object.keys(effect).sort().join(",")), status: typeof settled.status === "string" ? settled.status : settled.status?.tag, effects: settled.effects.map(effect => effect.tag) } });\n' + snippet);
      let traced = sampled;
      if (process.env.RASTER_TRACE_LANES === "1") {
        const at = traced.indexOf("operation-drain#");
        const relativeEnd = at < 0 ? -1 : traced.slice(at).search(end);
        const until = relativeEnd < 0 ? -1 : at + relativeEnd;
        const segment = at < 0 || until < 0 ? "" : traced.slice(at, until);
        const lane = /\},\s*"UserVisible"\s*\)\s*,\s*false/;
        if (!lane.test(segment)) console.warn("Browser drain-reason anchor unavailable");
        else traced = traced.slice(0, at) + segment.replace(lane, '}, "UserVisible", undefined, "operation-drain"), false') + traced.slice(until);
      }
      await route.fulfill({ response, body: traced });
    });
  }
  if (process.env.RASTER_TRACE_LANES === "1") {
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const start = body.indexOf("function serializeCommandIngressForActor");
      const end = body.indexOf("function serializeUiRefreshForActor", start);
      const enter = /return\s+serializePerActor\(`command-ingress:\$\{actorId\}`,\s*async\s*\(\)\s*=>\s*\{/;
      const run = /return\s+await\s+run\(\);/;
      const boundary = /await\s+drainIngressBoundaryRunsV1\(actorId\);/;
      const holders = /const\s+holders\s*=/;
      const actor = /const\s+raw\s*=\s*await\s*\(payload\.activation\s*\?\s*payload\.activation\.turn\(payload\.events,\s*budget,\s*payload\.commandPage\)\s*:\s*getShardClient\(\)\.turn\(actorId,\s*payload\.events,\s*budget,\s*payload\.commandPage\)\);/;
      const section = start < 0 || end < 0 ? "" : body.slice(start, end);
      if (!enter.test(section) || !run.test(section) || !boundary.test(section) || !holders.test(section) || !actor.test(body)) {
        console.warn("Browser lane trace anchors unavailable", { start, end, enter: enter.test(section), run: run.test(section), boundary: boundary.test(section), holders: holders.test(section), actor: actor.test(body) });
        await route.fulfill({ response });
        return;
      }
      const prefix = 'const rasterQueuedAt = performance.now(); const rasterReason = arguments[4] ?? "other"; ';
      const scoped = section.replace(enter, match => prefix + match + ' const rasterLane = (globalThis.__rasterLaneTiming ??= { lanes: {}, turn: { count: 0, ms: 0, max: 0 } }); const rasterBucket = (rasterLane.lanes[lane + "/" + rasterReason] ??= { count: 0, waitMs: 0, waitMax: 0, callbackMs: 0, boundaryMs: 0, ownedMs: 0 }); const rasterOwners = (globalThis.__rasterLaneOwners ??= new Map()); const rasterPriorOwner = rasterOwners.get(actorId); rasterOwners.set(actorId, rasterReason); const rasterEnteredAt = performance.now(); const rasterWait = rasterEnteredAt - rasterQueuedAt; rasterBucket.count++; rasterBucket.waitMs += rasterWait; rasterBucket.waitMax = Math.max(rasterBucket.waitMax, rasterWait);')
        .replace(run, 'try { return await run(); } finally { rasterBucket.callbackMs += performance.now() - rasterEnteredAt; }')
        .replace(boundary, 'const rasterBoundaryAt = performance.now(); try { await drainIngressBoundaryRunsV1(actorId); } finally { rasterBucket.boundaryMs += performance.now() - rasterBoundaryAt; }')
        .replace(holders, 'rasterBucket.ownedMs += performance.now() - rasterEnteredAt; if (rasterPriorOwner === undefined) rasterOwners.delete(actorId); else rasterOwners.set(actorId, rasterPriorOwner); const holders =');
      const refresh = /return\s+serializeCommandIngressForActor\(actorId,\s*run,\s*"UserVisible"\);/;
      if (!refresh.test(body)) console.warn("Browser refresh-reason anchor unavailable");
      const transformed = (body.slice(0, start) + scoped + body.slice(end)).replace(refresh, 'return serializeCommandIngressForActor(actorId, run, "UserVisible", undefined, "refresh-ui");').replace(actor, match => 'const rasterTurnAt = performance.now(); ' + match + ' const rasterTurnElapsed = performance.now() - rasterTurnAt; const rasterTurn = (globalThis.__rasterLaneTiming ??= { lanes: {}, turn: { count: 0, ms: 0, max: 0 } }).turn; rasterTurn.count++; rasterTurn.ms += rasterTurnElapsed; rasterTurn.max = Math.max(rasterTurn.max, rasterTurnElapsed); const rasterOwner = globalThis.__rasterLaneOwners?.get(actorId) ?? "other"; const rasterByReason = (rasterTurn.byReason ??= {}); const rasterR = (rasterByReason[rasterOwner] ??= { count: 0, ms: 0, events: {} }); rasterR.count++; rasterR.ms += rasterTurnElapsed; for (const event of payload.events.slice(0, 64)) { const kind = ["message", "timer", "action", "surface-shown", "surface-hidden", "ui-refresh", "cancel"].includes(event.kind) ? event.kind : "other"; rasterR.events[kind] = (rasterR.events[kind] ?? 0) + 1; }');
      await route.fulfill({ response, body: transformed });
    });
  }
  if (process.env.RASTER_REQUIRE_CANCEL_EDIT === "1") {
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🖌️Paint2dHost/✍️editing/⎋️cancellation/🟦️.ts"), async route => {
      const response = await route.fetch(); const body = await response.text();
      const anchor = /return\s+owner\.actor\s*!==\s*(?:undefined|void 0)\s*&&\s*owner\.actor\s*===\s*witness\.actor;/;
      const observe = /function observeSelectionCancellationV1\(owner, witness\)\s*\{/;
      if (!anchor.test(body) || !observe.test(body)) { console.warn("Browser cancellation witness anchor unavailable"); await route.fulfill({ response }); return; }
      await route.fulfill({ response, body: body.replace(observe, snippet => snippet + ' if (witness) performance.mark("raster.diagnostic.cancelWitnessOpportunity", { detail: { owner: { ...owner }, witness: { ...witness } } }); ').replace(anchor, 'const accepted = owner.actor !== void 0 && owner.actor === witness.actor; if (accepted) performance.mark("raster.diagnostic.cancelWitness", { detail: { ...witness } }); return accepted;') });
    });
  }
  if (process.env.RASTER_CHECK_CANCEL_USABILITY === "1") {
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/📬️typed-result/🟦️.ts"), async route => {
      const response = await route.fetch(); const body = await response.text();
      const terminal = /if\s*\(terminalOutput\s*!==\s*(?:undefined|void 0)\)\s*\{/g;
      const matches = [...body.matchAll(terminal)];
      if (!matches.length) { console.warn("Browser terminal trace anchor unavailable"); await route.fulfill({ response }); return; }
      const at = matches.at(-1)!.index!;
      const traced = body.slice(0, at) + 'if (terminal) performance.mark("raster.diagnostic.terminalSeen");\n' + body.slice(at);
      await route.fulfill({ response, body: traced });
    });
  }
  if (process.env.RASTER_TRACE_COALESCE_UI === "1") {
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts"), async route => {
      const response = await route.fetch();
      const body = await response.text();
      const listener = /noteGuestIngressV1\(instanceId\);\s*listener\(progress\);/;
      if (!listener.test(body)) {
        console.warn("Browser progress cadence anchor unavailable", response.status());
        await route.fulfill({ response });
        return;
      }
      const sampled = body.replace(listener, snippet => snippet.replace(
        "listener(progress);",
        'if (performance.getEntriesByName("raster.diagnostic.selectionStart").length && progress.historyPatch === undefined) { const turns = performance.getEntriesByName("raster.diagnostic.uiProgress"); performance.mark("raster.diagnostic.uiProgress"); if (turns.length % 16 !== 0) return; }\n listener(progress);',
      ));
      await route.fulfill({ response, body: sampled });
    });
  }
  const response = await page.goto(address, { waitUntil: "domcontentloaded" });
  assert(response?.ok(), "Raster preview did not return HTTP success");
  await page.locator("html[data-semio-os-ready],html[data-semio-os-error]").waitFor({ state: "attached", timeout: 120_000 });
  const bootFault = await page.locator("html").getAttribute("data-semio-os-error");
  assert(bootFault === null, "Normal React Raster boot failed " + bootFault);
  await dismissIntroduction(page);
  const surface = page.locator('[data-surface-id$=":raster-composite"]').first();
  const canvas = surface.locator("canvas").first();
  await canvas.waitFor({ state: "visible", timeout: 120_000 });
  await page.getByText(/^Canvas unavailable/).first().waitFor({ state: "hidden", timeout: 30_000 });
  await page.waitForFunction(() => Object.hasOwn(JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-assets-json") ?? "{}"), "semio-emblem"), null, { timeout: 60_000 });
  if (!touch) {
    const artifact = page.getByRole("navigation").getByRole("button", { name: "Artifact", exact: true });
    await artifact.click();
    await page.getByRole("treeitem", { name: /^Backdrop\b/, selected: true }).waitFor({ state: "visible", timeout: 15_000 });
    await page.getByRole("button", { name: "Artifact", exact: true, pressed: true }).click();
  }
  const editor = surface.getByRole("application", { name: "Image editor", exact: true });
  const box = await canvas.boundingBox();
  assert(box, "Raster canvas geometry unavailable");
  const point = { x: box.x + box.width * 0.53, y: box.y + box.height * 0.48 };
  const backdropKey = async () => surface.evaluate(element => {
    const layers = JSON.parse(element.getAttribute("data-layers-json") ?? "[]");
    return layers.find((layer: { id: string }) => layer.id === "backdrop")?.imageKey as string | undefined;
  });
  const clickTool = async (key: string, utility: string) => {
    if (touch) {
      const toggle = page.getByRole("button", { name: "Panel", exact: true });
      await toggle.tap();
      if (process.env.RASTER_DEBUG_TOUCH_PANEL === "1") console.log("Mobile Panel controls", (await page.locator("body").ariaSnapshot()).slice(0, 13000));
      const tool = page.getByRole("button", { name: "Tool", exact: true }).filter({ visible: true });
      const bucket = page.getByRole("tab", { name: "Bucket", exact: true }).or(page.getByRole("button", { name: "Bucket", exact: true })).filter({ visible: true }).first();
      if (!(await bucket.isVisible())) await tool.tap({ timeout: 8000 });
      await bucket.tap();
      await toggle.tap();
    } else {
      await editor.focus();
      await page.keyboard.press(key);
    }
    await surface.and(page.locator(`[data-scene-utility="${utility}"]:not([data-tool-transition])`)).waitFor({ state: "visible", timeout: 15_000 });
    assert(await editor.evaluate((element, at) => element.contains(document.elementFromPoint(at.x, at.y)), point), "Editor is obscured");
    return touch ? page.touchscreen.tap(point.x, point.y) : page.mouse.click(point.x, point.y);
  };

  const waitForBucketSettlement = process.env.RASTER_WAND_AFTER_BUCKET_SETTLED === "1";
  let tasksBeforeBucket: string[] = [];
  if (waitForBucketSettlement) {
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
    await page.locator('[data-semio-task-manager-tasks]').first().waitFor({ state: "visible", timeout: 15_000 });
    tasksBeforeBucket = await page.locator('[data-semio-task-manager-task^="operation:"]').evaluateAll(rows => rows.map(row => row.getAttribute("data-semio-task-manager-task")!).filter(Boolean));
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
  }
  assert.equal(await backdropKey(), "semio-emblem");
  await clickTool("g", "paintBucket");
  await page.waitForFunction(() => {
    const layers = JSON.parse(document.querySelector('[data-surface-id$=":raster-composite"]')?.getAttribute("data-layers-json") ?? "[]");
    const key = layers.find((layer: { id: string }) => layer.id === "backdrop")?.imageKey;
    return typeof key === "string" && key !== "semio-emblem";
  }, null, { timeout: 30_000 });
  const filled = await backdropKey();
  assert(filled);
  console.log("Bucket gesture published a new Backdrop image", filled);

  await surface.getByRole("status").filter({ hasText: /^Edit (applied|submitted)$/ }).waitFor({ state: "attached", timeout: 30_000 });
  if (waitForBucketSettlement) {
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
    await page.locator('[data-semio-task-manager-tasks]').first().waitFor({ state: "visible", timeout: 15_000 });
    const bucketTasks = await page.locator('[data-semio-task-manager-task^="operation:"]').evaluateAll((rows, before) => rows.map(row => row.getAttribute("data-semio-task-manager-task")!).filter(id => id && !before.includes(id)), tasksBeforeBucket);
    await surface.getByRole("status").filter({ hasText: /^Edit applied$/ }).waitFor({ state: "attached", timeout: 120_000 });
    await page.waitForFunction(before => [...document.querySelectorAll('[data-semio-task-manager-task^="operation:"]')].every(row => before.includes(row.getAttribute("data-semio-task-manager-task")!)), tasksBeforeBucket, { timeout: 120_000 });
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
    console.log("Bucket settled before Wand", { capturedTasks: bucketTasks });
  }
  if (process.env.RASTER_CHECK_CANCEL_USABILITY === "1") {
    await clickTool("w", "selectWand");
    const status = surface.getByRole("status").filter({ hasText: /^Editing image;/ });
    await status.waitFor({ timeout: 15_000 });
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
    const cancel = page.locator('[data-semio-task-manager-cancel^="operation:"]:visible').first();
    const cancelIdentity = await cancel.getAttribute("data-semio-task-manager-cancel");
    await page.evaluate(() => {
      const state = (globalThis as any).__rasterCancelUsability = { start: performance.now(), events: [] as any[] };
      const record = (kind: string, value: unknown) => { if (state.events.length < 200) state.events.push({ kind, at: Math.round(performance.now() - state.start), value }); };
      let previous = "";
      const scan = () => {
        const surface = document.querySelector('[data-surface-id$=":raster-composite"]');
        const layers = JSON.parse(surface?.getAttribute("data-layers-json") ?? "[]");
        const value = { key: layers.find((layer: { id: string }) => layer.id === "backdrop")?.imageKey, pending: [...(surface?.querySelectorAll('[role="status"]') ?? [])].some(node => /^Editing image;/.test(node.textContent ?? "")) };
        const encoded = JSON.stringify(value); if (encoded !== previous) { previous = encoded; record("surface", value); }
      };
      new MutationObserver(scan).observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true }); scan();
      new PerformanceObserver(list => { for (const entry of list.getEntries() as PerformanceMark[]) if (entry.name === "raster.diagnostic.terminalSeen" || entry.name === "raster.diagnostic.cancelWitness") record(entry.name.endsWith("cancelWitness") ? "cancel-witness" : "terminal-seen", { at: Math.round(entry.startTime - state.start), detail: entry.detail }); }).observe({ entryTypes: ["mark"] });
      record("armed", null);
    });
    await cancel.click({ timeout: 15_000 });
    await page.evaluate(() => (globalThis as any).__rasterCancelUsability.events.push({ kind: "cancel-click-returned", at: Math.round(performance.now() - (globalThis as any).__rasterCancelUsability.start) }));
    const pendingAtReturn = await status.isVisible();
    const cancellationDiagnostics = async (error: unknown) => {
      console.error("Strict cancellation probe diagnostic", JSON.stringify(await page.evaluate(() => ({
        events: (globalThis as any).__rasterCancelUsability?.events,
        observations: (performance.getEntriesByName("raster.diagnostic.cancelWitnessOpportunity") as PerformanceMark[]).slice(-12).map(entry => entry.detail),
        tasks: [...document.querySelectorAll("[data-semio-task-manager-task]")].map(row => [row.getAttribute("data-semio-task-manager-task"), row.getAttribute("data-semio-task-manager-state")]),
        measures: (performance.getEntriesByName("semio.hop.invoke") as PerformanceMeasure[]).filter(entry => /cancel|paintStroke|selectPixels/i.test(String(entry.detail?.actionId))).map(entry => ({ action: entry.detail?.actionId, elapsed: Math.round(entry.duration) })),
      }))));
      throw error;
    };
    if (process.env.RASTER_REQUIRE_CANCEL_EDIT === "1") await page.waitForFunction(() => performance.getEntriesByName("raster.diagnostic.cancelWitness").length > 0, null, { timeout: 30_000 }).catch(cancellationDiagnostics);
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
    await editor.focus(); await page.keyboard.press("b");
    await surface.and(page.locator('[data-scene-utility="paintBrush"]:not([data-tool-transition])')).waitFor({ state: "visible", timeout: 30_000 });
    await page.mouse.move(point.x - 6, point.y); await page.mouse.down(); await page.mouse.move(point.x + 6, point.y + 6, { steps: 6 }); await page.mouse.up();
    await page.evaluate(() => (globalThis as any).__rasterCancelUsability.events.push({ kind: "stroke-returned", at: Math.round(performance.now() - (globalThis as any).__rasterCancelUsability.start) }));
    let strictResult: unknown = null;
    if (process.env.RASTER_REQUIRE_CANCEL_EDIT === "1") {
      await page.getByRole("button", { name: "Tasks", exact: true }).click();
      const exactRow = page.locator('[data-semio-task-manager-task]').filter({ has: page.locator('[data-semio-task-manager-cancel="' + cancelIdentity + '"]') });
      await exactRow.waitFor({ state: "visible", timeout: 15_000 });
      const taskState = await exactRow.getAttribute("data-semio-task-manager-state");
      assert.equal(taskState, "cancelling", "The original task must still be cancelling when the brush is submitted");
      const submittedWhileCancelling = await page.evaluate(() => Math.round(performance.now() - (globalThis as any).__rasterCancelUsability.start));
      const paint = page.waitForFunction(before => {
        const surface = document.querySelector('[data-surface-id$=":raster-composite"]');
        const layers = JSON.parse(surface?.getAttribute("data-layers-json") ?? "[]");
        const key = layers.find((layer: { id: string }) => layer.id === "backdrop")?.imageKey;
        return typeof key === "string" && key !== before ? key : null;
      }, filled, { timeout: 90_000, polling: 100 }).then(async handle => ({
        key: await handle.jsonValue(),
        at: await page.evaluate(() => Math.round(performance.now() - (globalThis as any).__rasterCancelUsability.start)),
      })).catch(cancellationDiagnostics);
      const retired = exactRow.waitFor({ state: "hidden", timeout: 120_000 }).then(() => page.evaluate(() => Math.round(performance.now() - (globalThis as any).__rasterCancelUsability.start)));
      const [published, taskRetired] = await Promise.all([paint, retired]);
      assert.equal(await backdropKey(), published.key, "The new paint must survive cancellation retirement");
      strictResult = { taskState, submittedWhileCancelling, taskRetired, published };
      await page.getByRole("button", { name: "Tasks", exact: true }).click();
    } else {
      await status.waitFor({ state: "hidden", timeout: 100_000 });
      await page.waitForTimeout(3000);
    }
    const result = await page.evaluate(() => { const state = (globalThis as any).__rasterCancelUsability; return { events: state.events, actions: (performance.getEntriesByName("semio.hop.invoke") as PerformanceMeasure[]).filter(entry => entry.startTime >= state.start && /cancel|paintStroke|selectPixels/i.test(String(entry.detail?.actionId))).map(entry => ({ action: entry.detail?.actionId, start: Math.round(entry.startTime - state.start), end: Math.round(entry.startTime + entry.duration - state.start), detail: entry.detail })) }; });
    console.log("Cancellation usability JSON", JSON.stringify({ cancelIdentity, pendingAtReturn, beforeKey: filled, afterKey: await backdropKey(), strictResult, ...result }));
    if (process.env.RASTER_REQUIRE_CANCEL_EDIT === "1") {
      const witness = result.events.find((event: { kind: string }) => event.kind === "cancel-witness");
      assert(witness, "A matching positive cancelling witness must precede editing");
      assert(result.actions.some((action: { action: unknown }) => action.action === "paintStroke"), "The brush must reach the real command route");
    }
  }
  if (process.env.RASTER_CHECK_WAND_CANCEL === "1") {
    await clickTool("w", "selectWand");
    await surface.getByRole("status").filter({ hasText: /^Finding matching pixels;/ }).waitFor({ timeout: 15_000 });
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
    const cancel = page.locator('[data-semio-task-manager-cancel^="operation:"]:visible');
    if (process.env.RASTER_TRACE_CANCEL === "1") await page.evaluate(() => { performance.mark("raster.diagnostic.cancelStart"); (globalThis as any).__rasterLaneTiming = { lanes: {}, turn: { count: 0, ms: 0, max: 0 } }; });
    const escapeCancellation = process.env.RASTER_CANCEL_WITH_ESCAPE === "1";
    const keyboardStarted = escapeCancellation ? await page.evaluate(() => performance.now()) : 0;
    if (escapeCancellation) {
      await cancel.waitFor({ state: "visible", timeout: 15_000 });
      await page.getByRole("button", { name: "Tasks", exact: true }).click();
      await editor.focus();
      await page.keyboard.press("Escape");
      await page.keyboard.press("Escape");
      await page.getByRole("button", { name: "Tasks", exact: true }).click();
    } else await cancel.click({ timeout: 15_000 }).catch(async error => {
      console.error("Wand task controls", (await page.locator("body").ariaSnapshot()).slice(0, 6500));
      throw error;
    });
    const cancelledAt = performance.now();
    if (process.env.RASTER_TRACE_CANCEL === "1") await page.evaluate(() => performance.mark("raster.diagnostic.cancelClickReturned"));
    await cancel.waitFor({ state: "hidden", timeout: 90_000 }).catch(async error => {
      console.error("Wand cancellation diagnostics", await page.evaluate(() => ({
        text: document.body.innerText.slice(0, 3200),
        invokes: performance.getEntriesByName("semio.hop.invoke").map(entry => ({
          action: (entry as PerformanceMeasure).detail?.actionId,
          duration: entry.duration,
        })).filter(row => /cancel|selectPixels/i.test(row.action)),
      })));
      throw error;
    });
    if (process.env.RASTER_TRACE_CANCEL === "1") await page.evaluate(() => performance.mark("raster.diagnostic.cancelRowHidden"));
    await surface.getByRole("status").filter({ hasText: /^Finding matching pixels;/ }).waitFor({ state: "hidden", timeout: 30_000 });
    if (process.env.RASTER_TRACE_CANCEL === "1") {
      await page.evaluate(() => performance.mark("raster.diagnostic.cancelStatusHidden"));
      console.log("Cancellation phase timing", await page.evaluate(() => {
        const start = performance.getEntriesByName("raster.diagnostic.cancelStart").at(-1)?.startTime ?? 0;
        const offset = (name: string) => Math.round((performance.getEntriesByName("raster.diagnostic." + name).at(-1)?.startTime ?? start) - start);
        const drains = (performance.getEntriesByName("raster.diagnostic.operationDrain") as PerformanceMeasure[]).filter(entry => entry.startTime >= start);
        const invokes = (performance.getEntriesByName("semio.hop.invoke") as PerformanceMeasure[]).filter(entry => entry.startTime >= start && /cancel|selectPixels/i.test(String(entry.detail?.actionId))).slice(-32).map(entry => ({ action: entry.detail?.actionId, startMs: Math.round(entry.startTime - start), durationMs: Math.round(entry.duration) }));
        return { lanes: (globalThis as any).__rasterLaneTiming ?? null, clickReturnedMs: offset("cancelClickReturned"), rowHiddenMs: offset("cancelRowHidden"), statusHiddenMs: offset("cancelStatusHidden"), drainCount: drains.length, drainMs: Math.round(drains.reduce((sum, entry) => sum + entry.duration, 0)), submitMs: Math.round(drains.reduce((sum, entry) => sum + entry.detail.submitMs, 0)), settleMs: Math.round(drains.reduce((sum, entry) => sum + entry.detail.settleMs, 0)), statuses: [...new Set(drains.map(entry => entry.detail.status))], effects: drains.reduce((counts, entry) => { for (const effect of entry.detail.effects) counts[effect] = (counts[effect] ?? 0) + 1; return counts; }, {} as Record<string, number>), invokes };
      }));
      if (process.env.RASTER_TRACE_LANES === "1") console.log("Actor lane timing JSON", JSON.stringify(await page.evaluate(() => (globalThis as any).__rasterLaneTiming ?? null)));
    }
    assert.equal(await backdropKey(), filled, "The cancelled selection changed source pixels");
    const hasContour = await surface.locator('canvas[aria-hidden="true"]').evaluate(node => {
      const canvas = node as HTMLCanvasElement;
      const data = canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data;
      return data?.some((channel, index) => index % 4 === 3 && channel !== 0) ?? false;
    });
    assert(!hasContour, "The cancelled wand must publish no selection outline");
    if (escapeCancellation) {
      const requests = await page.evaluate(start => (performance.getEntriesByName("semio.hop.invoke") as PerformanceMeasure[])
        .filter(entry => entry.startTime >= start && entry.detail?.actionId === "cancelTypedOperation").length, keyboardStarted);
      assert.equal(requests, 1, "Repeated Escape must send one cancellation for the pending selection");
    }
    console.log(escapeCancellation ? "Escape cancelled the pending wand without publishing a selection" : "The Tasks panel cancelled the pending wand without publishing a selection", Math.round(performance.now()-cancelledAt), "ms");
    await page.getByRole("button", { name: "Tasks", exact: true }).click();
  }
  if (process.env.RASTER_CHECK_SELECTION_SHAPES === "1") {
    const contour = (cleared: boolean) => {
      const overlay = document.querySelector<HTMLCanvasElement>('[data-surface-id$=":raster-composite"] canvas[aria-hidden="true"]');
      const data = overlay?.getContext("2d")?.getImageData(0, 0, overlay.width, overlay.height).data;
      if (!data) return false;
      for (let i = 0; i < data.length; i += 4) {
        if (data[i + 3] >= 180 && data[i] > 245 && data[i + 1] > 245 && data[i + 2] > 245) return !cleared;
      }
      return cleared;
    };
    const relative = (x: number, y: number) => ({ x: box.x + box.width * x, y: box.y + box.height * y });
    const start = relative(0.47, 0.43);
    const end = relative(0.55, 0.53);
    const corner = relative(0.45, 0.55);
    for (const [label, shortcut, utility] of [
      ["Marquee Select", "m", "selectMarquee"],
      ["Ellipse Select", "", "selectEllipse"],
      ["Lasso Select", "l", "selectLasso"],
    ] as const) {
      if (process.env.RASTER_CHECK_SELECTION_SHAPES_ONLY && !process.env.RASTER_CHECK_SELECTION_SHAPES_ONLY.split(",").includes(utility)) continue;
      if (shortcut) {
        await editor.focus();
        await page.keyboard.press(shortcut);
      } else {
        const toolPanel = page.getByRole("button", { name: "Tool", exact: true }).filter({ visible: true }).first();
        if (await toolPanel.getAttribute("aria-pressed") !== "true") await toolPanel.click();
        await page.getByRole("tab", { name: label, exact: true }).click();
        if (await toolPanel.getAttribute("aria-pressed") === "true") await toolPanel.click();
      }
      await surface.and(page.locator(`[data-scene-utility="${utility}"]:not([data-tool-transition])`)).waitFor({ state: "visible", timeout: 15_000 });
      assert(await editor.evaluate((element, at) => element.contains(document.elementFromPoint(at.x, at.y)), start), "Selection start is obscured");
      console.log("Selection tool activated", label);
      const began = performance.now();
      if (utility === "selectLasso" && process.env.RASTER_CHECK_KEYBOARD_LASSO === "1") {
        await editor.focus();
        assert.match((await editor.getAttribute("aria-description")) ?? "", /Enter adds a lasso vertex/);
        const announcement = surface.locator('[role="status"][aria-live="polite"]');
        await page.keyboard.press("Enter");
        await announcement.filter({ hasText: "Lasso vertex added: 1" }).waitFor({ state: "attached" });
        await page.keyboard.press("Escape");
        await announcement.filter({ hasText: "Lasso cancelled" }).waitFor({ state: "attached" });
        await page.keyboard.press("Space");
        await announcement.filter({ hasText: "Add at least three lasso vertices" }).waitFor({ state: "attached" });
        await page.keyboard.press("Enter");
        for (let step = 0; step < 6; step++) await page.keyboard.press("ArrowRight");
        await page.keyboard.press("Enter");
        for (let step = 0; step < 6; step++) await page.keyboard.press("ArrowDown");
        await page.keyboard.press("Enter");
        await announcement.filter({ hasText: "Lasso vertex added: 3" }).waitFor({ state: "attached" });
        await page.keyboard.press("Space");
      } else {
      await page.mouse.move(start.x, start.y);
      await page.mouse.down();
      await page.mouse.move(end.x, end.y, { steps: 6 });
      if (shortcut === "l") await page.mouse.move(corner.x, corner.y, { steps: 6 });
      await page.mouse.up();
      }
      await page.waitForFunction(contour, false, { timeout: 90_000, polling: 300 }).catch(async error => {
        console.error("Selection diagnostics", label, await editor.ariaSnapshot(), await surface.innerText());
        throw error;
      });
      if (utility === "selectMarquee" && process.env.RASTER_RECTANGLE_TIMING === "1") console.log("[RECTANGLE TIMING]", JSON.stringify({ elapsedMs: Math.round(performance.now() - began), oracle: "visible selection contour" }));
      assert.equal(await backdropKey(), filled, label + " must preserve source pixels");
      console.log(label + " painted a visible contour", Math.round(performance.now()-began), "ms");
      await editor.focus();
      await page.keyboard.press("Escape");
      await page.waitForFunction(contour, true, { timeout: 90_000, polling: 300 });
    }
  }
  if (process.env.RASTER_SKIP_WAND === "1") process.exitCode = 0;
  else {
  if (process.env.RASTER_TRACE_SELECTION === "1") await page.evaluate(() => { performance.mark("raster.diagnostic.selectionStart"); (globalThis as any).__rasterLaneTiming = { lanes: {}, turn: { count: 0, ms: 0, max: 0 } }; });
  const tracePath = process.env.RASTER_WAND_TRACE_PATH;
  const trace = tracePath ? await page.context().newCDPSession(page) : undefined;
  if (trace) {
    await trace.send("Tracing.start", {
      categories: "toplevel,v8,blink.user_timing,disabled-by-default-v8.cpu_profiler",
      transferMode: "ReturnAsStream",
    });
    await page.evaluate(() => performance.mark("raster.profile.wandStart"));
  }
  const clockCounts = async () => (await Promise.all(page.workers().map(async worker => {
    const totals = await worker.evaluate(() => (globalThis as any).__rasterClockCounts ?? null).catch(() => null);
    return totals === null ? null : { url: worker.url(), totals };
  }))).filter(value => value !== null);
  const clocksBefore = process.env.RASTER_WAND_CLOCK_COUNTS === "1" ? await clockCounts() : undefined;
  if (paired) {
    const reset=await Promise.all(page.workers().map(async worker=>worker.evaluate(()=>{const p=(globalThis as any).__rasterWandProbe;if(!p)return false;if(p.active!==0)throw Error("Guest poll active before Wand probe");p.monotonic=0;p.operation=0;p.rows=[];p.dropped=0;p.overlap=0;return true;}).catch(()=>false)));
    assert(reset.some(Boolean),"Instrumented guest worker was not found");
    await page.evaluate(()=>{(globalThis as any).__rasterWandTurns={rows:[],dropped:0,startEpochMs:performance.timeOrigin+performance.now()};});
  }
  const wandStarted = performance.now();
  await clickTool("w", "selectWand");
  const contrast = await page.waitForFunction(() => {
    const overlay = document.querySelector<HTMLCanvasElement>('[data-surface-id$=":raster-composite"] canvas[aria-hidden="true"]');
    const data = overlay?.getContext("2d")?.getImageData(0, 0, overlay.width, overlay.height).data;
    if (!data) return false;
    let black = 0, white = 0;
    let minX = overlay.width, minY = overlay.height, maxX = -1, maxY = -1;
    for (let i = 0; i < data.length; i += 4) {
      if (data[i + 3] < 180) continue;
      const dark = data[i] < 6 && data[i + 1] < 6 && data[i + 2] < 6;
      const light = data[i] > 245 && data[i + 1] > 245 && data[i + 2] > 245;
      if (!dark && !light) continue;
      if (dark) black++;
      if (light) white++;
      const x = (i / 4) % overlay.width, y = Math.floor(i / 4 / overlay.width);
      minX = Math.min(minX, x); minY = Math.min(minY, y);
      maxX = Math.max(maxX, x); maxY = Math.max(maxY, y);
    }
    return white > 0 ? { black, white, bounds: [minX, minY, maxX, maxY], overlayExtent: [overlay.width, overlay.height] } : false;
  }, null, { timeout: 90_000, polling: 300 }).catch(async error => {
    console.error("Wand diagnostic", await surface.evaluate(element => ({
      text: element.textContent?.slice(0, 1000),
      notices: [...document.querySelectorAll("[data-notice-code]")].map(node => node.getAttribute("data-notice-code")),
      canvases: [...element.querySelectorAll("canvas")].map(node => ({hidden:node.getAttribute("aria-hidden"),width:node.width,height:node.height})),
      invocations: performance.getEntriesByType("measure").map(entry => (entry as PerformanceMeasure).detail).filter(detail => detail?.actionId === "selectPixels").slice(-10),
    })));
    throw error;
  });
  console.log("Magic wand drew a visible selection boundary", { elapsedMs: Math.round(performance.now() - wandStarted), ...await contrast.jsonValue() });
  await contrast.dispose();
  if (stageMetrics) {
    const deadline = Date.now() + 30_000;
    while (stageLines.length === 0 && Date.now() < deadline) await page.waitForTimeout(100);
    assert.equal(stageLines.length, 1, "Expected exactly one completed Wand stage aggregate");
    console.log("[WAND STAGES]", stageLines[0]);
  }
  if (outerMetrics) {
    const deadline = Date.now() + 30_000;
    while (!outerLines.some(line => line.includes("boundary=terminal-page")) && Date.now() < deadline) await page.waitForTimeout(100);
    const terminal = outerLines.filter(line => line.includes("boundary=terminal-page"));
    assert.equal(terminal.length, 1, "Expected one mounted Wand terminal-page measurement");
    assert(terminal[0]?.includes("missing_clock=0 conflict=false"), "Mounted Wand clock samples or ownership are incomplete");
    for (const line of outerLines) console.log("[WAND OUTER]", line);
  }
  if (paired) {
    const visibleEpochMs=await page.evaluate(()=>performance.timeOrigin+performance.now());
    await page.waitForTimeout(2000);
    const turns=await page.evaluate(()=>({...(globalThis as any).__rasterWandTurns,endEpochMs:performance.timeOrigin+performance.now()}));
    const workers=(await Promise.all(page.workers().map(async worker=>({url:worker.url(),data:await worker.evaluate(()=>(globalThis as any).__rasterWandProbe??null).catch(()=>null)})))).filter(row=>row.data!==null);
    assert(workers.length,"No instrumented guest worker at sample end");
    const after=await witnessWandCandidate(process.env.RASTER_GUEST_BUILD_CAPTURE!,process.env.RASTER_TEST_GUEST_PACKAGE!);
    assert.deepEqual(after,wandWitness,"Guest or indexed source changed during probe");
    await writeFile(wandOutput!,JSON.stringify({schema:"semio.raster.wand-paired-diagnostic/v1",witness:wandWitness,visibleEpochMs,turns,workers})+"\n");
    console.log("[WAND PAIRED]",JSON.stringify({path:wandOutput,turns:turns.rows.length,workers:workers.map(w=>({url:w.url,polls:w.data.rows.length,dropped:w.data.dropped,overlap:w.data.overlap})),stage:"unknown"}));
  }
  if (clocksBefore) console.log("Wand clock counts", JSON.stringify({ before: clocksBefore, after: await clockCounts() }));

  if (trace && tracePath) {
    await page.evaluate(() => performance.mark("raster.profile.wandEnd"));
    const completed = new Promise<string>((resolve, reject) => trace.once("Tracing.tracingComplete", event => {
      if (event.stream) resolve(event.stream);
      else reject(Error("Chromium returned no Wand trace stream"));
    }));
    await trace.send("Tracing.end");
    const handle = await completed;
    const output = Bun.file(tracePath).writer();
    try {
      let eof = false;
      while (!eof) {
        const part = await trace.send("IO.read", { handle, size: 262_144 });
        output.write(part.base64Encoded ? Buffer.from(part.data, "base64") : part.data);
        eof = part.eof;
      }
    } finally {
      await output.end();
      await trace.send("IO.close", { handle });
      await trace.detach();
    }
    console.log("Chromium Wand trace written");
  }

  if (process.env.RASTER_TRACE_SELECTION === "1") {
    console.log("Selection drain timing", await page.evaluate(() => {
      const entries = (performance.getEntriesByName("raster.diagnostic.operationDrain") as PerformanceMeasure[])
        .filter(entry => entry.startTime >= (performance.getEntriesByName("raster.diagnostic.selectionStart").at(-1)?.startTime ?? Infinity));
      const sums = entries.reduce((result, entry) => {
        for (const effect of entry.detail.effects) result[effect] = (result[effect] ?? 0) + 1;
        return result;
      }, {} as Record<string, number>);
      return {
        lanes: (globalThis as any).__rasterLaneTiming ?? null,
        count: entries.length,
        uiProgress: performance.getEntriesByName("raster.diagnostic.uiProgress").length,
        workMs: Math.round(entries.reduce((sum, entry) => sum + entry.duration, 0)),
        status: [...new Set(entries.map(entry => entry.detail.status))],
        submitMs: Math.round(entries.reduce((sum, entry) => sum + entry.detail.submitMs, 0)),
        settledMs: Math.round(entries.reduce((sum, entry) => sum + entry.detail.settleMs, 0)),
        effectKinds: [...new Set(entries.flatMap(entry => entry.detail.effectKinds))],
        effects: sums,
        first: entries.slice(0, 3).map(entry => Math.round(entry.duration)),
        last: entries.slice(-3).map(entry => Math.round(entry.duration)),
      };
    }));
    if (process.env.RASTER_TRACE_LANES === "1") console.log("Actor lane timing JSON", JSON.stringify(await page.evaluate(() => (globalThis as any).__rasterLaneTiming ?? null)));
  }

  assert.equal(await backdropKey(), filled, "The wand must preserve source pixels");
  }
} finally {
  await browser.close();
}
