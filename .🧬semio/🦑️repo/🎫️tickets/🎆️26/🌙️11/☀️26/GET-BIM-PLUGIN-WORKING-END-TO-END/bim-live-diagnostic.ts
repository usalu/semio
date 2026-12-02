import { mkdir, writeFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
const load = (name: string) => import(pathToFileURL(resolve(name)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const output = join(import.meta.dirname, "🗑️generated");
const url = process.env.BIM_SMOKE_URL ?? "http://127.0.0.1:6302/?example=house";
const traceArchive = process.env.BIM_TRACE_ARCHIVE;
const shortTrace = ["bridge", "worker", "scheduler", "turn", "pass", "refresh"].includes(traceArchive ?? "");
const label = process.env.BIM_DIAGNOSTIC_LABEL ?? (shortTrace || traceArchive === "flow" ? `bim-live-archive-${traceArchive}` : traceArchive ? "bim-live-archive" : new URL(url).searchParams.get("example") === "demo" ? "bim-live-demo" : "bim-live-house-corrected");
const configuredDelays = process.env.BIM_DIAGNOSTIC_DELAYS?.split(",").map(Number);
const traceActorStack = process.env.BIM_TRACE_ACTOR_STACK === "1";
await mkdir(output, { recursive: true });
const messages: string[] = [];
const browser = await launchBrowserV1(browserLaunchOptionsV1());
try {
 const page = await browser.newPage({ viewport: { width: 1440, height: 960 } });
 await page.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
 if (traceActorStack) {
   await page.route(href => decodeURIComponent(href.pathname).endsWith("/🟨️shard-worker.js"), async route => {
     const response = await route.fetch();
     const body = await response.text();
     const marker = `
Error.stackTraceLimit = 80;
const bimOriginalConsoleError = console.error.bind(console);
console.error = (...args) => {
  if (args.some(value => /retains unpaid custody|semio-plugin panic|original retained turn completed/i.test(String(value)))) {
    console.debug("[BIM actor stack]", new Error("retained owner trace").stack);
  }
  bimOriginalConsoleError(...args);
};
`;
     await route.fulfill({ response, body: marker + body });
   });
 }
 if (traceArchive) {
  const traces = [
   { suffix: "/🧾️app-channel/🧳️archive-transfer/🟦️.ts", replacements: [
    ["const label = channelLabel(name, this.appId);", 'const label = channelLabel(name, this.appId); console.debug("[BIM archive probe] start", label); let bimArchiveStatus;'],
    ["if (answer.status) {", 'if (answer.status) { const status = JSON.stringify(answer.status); if (status !== bimArchiveStatus) { bimArchiveStatus = status; console.debug("[BIM archive probe] status", status); }'],
    ['if (step.outcome.kind === "ready") return { completed };', 'if (step.outcome.kind === "ready") { console.debug("[BIM archive probe] acknowledged", label, completed); return { completed }; }'],
   ] },
   { suffix: "/⚡️host-effects/📥️document-load-effects/🟦️.ts", replacements: [
    ["ownedLoad?.finish(loaded);", 'console.debug("[BIM archive probe] loadDocumentPair returned", loaded, current()); ownedLoad?.finish(loaded);'],
    ["await refreshHistorySnapshot(baseSession);", 'console.debug("[BIM archive probe] history refresh start"); await refreshHistorySnapshot(baseSession); console.debug("[BIM archive probe] history refresh returned");'],
   ] },
   { suffix: "/🏛️ShellHost/⚡️host-effects/🟦️.ts", replacements: [
    ["if (!loaded) break;", 'console.debug("[BIM archive probe] document effect returned", loaded); if (!loaded) break;'],
    ["const nextSession = { ...baseSession, viewState: nextViewState };", 'const nextSession = { ...baseSession, viewState: nextViewState }; const bimTraceLoad = effects.some(effect => typeof effect === "object" && effect && "loadDocument" in effect); if (bimTraceLoad) console.debug("[BIM archive probe] post-effect owner current", isCurrentEffectOwner(effectOwner));'],
    ["if (contributor) {", 'if (bimTraceLoad) console.debug("[BIM archive probe] contributor", Boolean(contributor)); if (contributor) {'],
    ["if (effectOwner.browserActor !== void 0) {", 'if (bimTraceLoad) console.debug("[BIM archive probe] refresh route", refreshScope.kind, effectOwner.browserActor !== void 0, isSpawnedPluginSession, shellDialogSessionIsCurrentV1(shellStateRef.current.pluginRuntime.session, nextSession)); if (effectOwner.browserActor !== void 0) {'],
    ["effectOwner.browserActor.refresh(nextSession);", '{ if (effects.some(effect => typeof effect === "object" && effect && "loadDocument" in effect)) console.debug("[BIM archive probe] scheduling actor refresh", refreshScope.kind); effectOwner.browserActor.refresh(nextSession); }'],
    ["await refreshUi(nextSession, refreshScope", 'if (bimTraceLoad) console.debug("[BIM archive probe] local UI refresh start"); await refreshUi(nextSession, refreshScope'],
    ["windowViewInputChanged || hostEffectsRewriteGuestRenderInputsV1(effects) || nextViewState !== baseSession.viewState);", 'windowViewInputChanged || hostEffectsRewriteGuestRenderInputsV1(effects) || nextViewState !== baseSession.viewState); if (bimTraceLoad) console.debug("[BIM archive probe] local UI refresh returned");'],
   ] },
  ];
  if (["pass", "turn", "scheduler", "worker", "bridge"].includes(traceArchive)) traces.push(
   { suffix: "/🏛️ShellHost/🔁️contributions-refresh/🟦️.ts", replacements: [
    ["const refreshOwner = captureEffectOwner(nextSession, captureDialogOrigin(nextSession));", 'const refreshOwner = captureEffectOwner(nextSession, captureDialogOrigin(nextSession)); console.debug("[BIM archive probe] refresh pass start", nextSession.instanceId, scopeArg.kind, replaceBodies);'],
    ["const windowInstances = sessionWindowInstances(nextSession.app, extraInstancesForFetch);", 'const windowInstances = sessionWindowInstances(nextSession.app, extraInstancesForFetch); console.debug("[BIM archive probe] refresh windows", generation, windowInstances.length);'],
    ["if (bodyRequest) {", 'if (bodyRequest) { console.debug("[BIM archive probe] refresh body request", generation, bodyRequest.windows?.length, bodyRequest.panels?.length);'],
    ["if (generation !== refreshGenerationRef.current && !(replaceBodies && generation === replaceBodiesGenerationRef.current)) return;", 'console.debug("[BIM archive probe] refresh body response", generation); if (generation !== refreshGenerationRef.current && !(replaceBodies && generation === replaceBodiesGenerationRef.current)) return;'],
   ] },
   { suffix: "/🔌️PluginRuntime/🧩️module-loader/🟦️.ts", replacements: [
    ["if (events.length === 0) return {};", 'console.debug("[BIM archive probe] module refresh events", instanceId, events.length); if (events.length === 0) return {};'],
    ["const missingSurfaceIds = missingAtSubmission();", 'const missingSurfaceIds = missingAtSubmission(); console.debug("[BIM archive probe] module refresh missing surfaces", [...missingSurfaceIds]);'],
    ['{ lane: "UserVisible", activation }\n            ),', '{ lane: "UserVisible", activation }\n            ).then(first => { console.debug("[BIM archive probe] module initial turn returned", first.status, first.uiPatches.length, first.effects.length); return first; }),'],
    ["return settled;", 'console.debug("[BIM archive probe] module refresh settled", instanceId); return settled;'],
    ["throw explainUiIntakeFailure(instanceId, requestedSurfaceIds, error);", 'console.debug("[BIM archive probe] module refresh rejected", instanceId, String(error)); throw explainUiIntakeFailure(instanceId, requestedSurfaceIds, error);'],
   ] },
  );
  if (traceArchive === "turn") traces.push({ suffix: "/🔌️PluginRuntime/🔁️turn-settle/🟦️.ts", replacements: [
   ["const results = [initial];", 'const results = [initial]; const bimTraceTurn = call?.label?.includes(":refresh-ui#"); if (bimTraceTurn) console.debug("[BIM archive probe] settle initial", wireTurnStatusTag(initial.status), initial.uiPatches.length, initial.effects.length, requestedSurfaceIds?.size);'],
   ['let acknowledgements = await hopTrace.timeAsync("turn.accept", { actorId, patches: initial.uiPatches.length }, () => acknowledge(initial));', 'let acknowledgements = await hopTrace.timeAsync("turn.accept", { actorId, patches: initial.uiPatches.length }, () => acknowledge(initial)); if (bimTraceTurn) console.debug("[BIM archive probe] settle initial accepted", acknowledgements.length);'],
   ["await drainIngressBoundaryRunsV1(actorId);", 'if (bimTraceTurn && (continuation < 3 || continuation % 128 === 0)) console.debug("[BIM archive probe] settle ingress start", continuation); await drainIngressBoundaryRunsV1(actorId); if (bimTraceTurn && (continuation < 3 || continuation % 128 === 0)) console.debug("[BIM archive probe] settle ingress returned", continuation);'],
   ["results.push(continued);", 'results.push(continued); if (bimTraceTurn && (continuation < 3 || continuation % 128 === 0)) console.debug("[BIM archive probe] settle continuation returned", continuation, wireTurnStatusTag(continued.status), continued.uiPatches.length, continued.effects.length);'],
  ] });
  if (["scheduler", "worker", "bridge"].includes(traceArchive)) traces.push(
   { suffix: "/🔌️PluginRuntime/🧵️turn-dispatch/🟦️.ts", replacements: [
    ["const raw = await (payload.activation ?", 'if (payload.events.length >= 15) console.debug("[BIM archive probe] scheduler turn start", actorId, payload.events.length); const raw = await (payload.activation ?'],
    ["const result = deliverWorkspaceClipboardTurn(actorId, coerceTurnResult(raw));", 'if (payload.events.length >= 15) console.debug("[BIM archive probe] scheduler raw turn returned", actorId, payload.events.length); const result = deliverWorkspaceClipboardTurn(actorId, coerceTurnResult(raw));'],
    ["for (const waiter of payload.waiters) waiter.resolve(result);", 'if (payload.events.length >= 15) console.debug("[BIM archive probe] scheduler resolving", actorId, payload.events.length, payload.waiters.length); for (const waiter of payload.waiters) waiter.resolve(result);'],
    ["for (const waiter of payload.waiters) waiter.reject(error);", '{ if (payload.events.length >= 15) console.debug("[BIM archive probe] scheduler rejecting", actorId, payload.events.length, String(error)); for (const waiter of payload.waiters) waiter.reject(error); }'],
   ] },
   { suffix: "/📮️shard-client/🪪️exact-activation/🟦️.ts", replacements: [
    ["const batch = deferred.length > 0 ? [...deferred, ...events] : events;", 'const batch = deferred.length > 0 ? [...deferred, ...events] : events; const bimTraceBatch = events.length >= 15; if (bimTraceBatch) console.debug("[BIM archive probe] activation batch start", events.length, batch.length);'],
    ["answers.push(answer);", 'answers.push(answer); if (bimTraceBatch) console.debug("[BIM archive probe] activation crossing returned", index, slice.at(0)?.kind, answer?.status?.tag, answer?.uiPatches?.length);'],
    ["if (owner) this.hub.uiAcknowledgements.recordInstanceTurn(owner, result);", 'if (bimTraceBatch) console.debug("[BIM archive probe] activation batch merged", answers.length, left); if (owner) this.hub.uiAcknowledgements.recordInstanceTurn(owner, result); if (bimTraceBatch) console.debug("[BIM archive probe] activation batch recorded");'],
   ] },
  );
  if (traceArchive === "worker" || traceArchive === "bridge") traces.push({ suffix: "/🧵️shard/🟨️shard-worker.js", replacements: [
   ["leaveTurn = await enterActorTurn(actorId);", 'const bimTraceSurface = kind === "turn" && msg.events?.[0]?.kind === "surface-visible"; if (bimTraceSurface) console.debug("[BIM archive probe] worker incoming surface", requestId, msg.events[0].payload?.surface?.surface); leaveTurn = await enterActorTurn(actorId); if (bimTraceSurface) console.debug("[BIM archive probe] worker admitted surface", requestId);'],
   ["let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);", 'let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget); if (bimTraceSurface) console.debug("[BIM archive probe] worker surface poll returned", requestId, result.status?.tag, result.uiPatches?.length);'],
   ['reply(requestId, result, timings, beat("turn-step"));', 'if (bimTraceSurface) console.debug("[BIM archive probe] worker surface reply", requestId, driveStopped, drivePolls); reply(requestId, result, timings, beat("turn-step"));'],
  ] });
  if (traceArchive === "bridge") traces.push({ suffix: "/🏬️bim/🌉️bridge.js", replacements: [
   ["if (contextReady) await succession.advance();", 'if (contextReady) { const low = originalSource.lowWater; if (low) console.debug("[BIM archive probe] bridge succession start"); await succession.advance(); if (low) console.debug("[BIM archive probe] bridge succession returned"); }'],
   ["this.#successor ??= await this.#kernel.succeed();", 'console.debug("[BIM archive probe] bridge awaiting successor"); this.#successor ??= await this.#kernel.succeed(); console.debug("[BIM archive probe] bridge successor returned");'],
   ["poll: (events, commandPage, coldPairPage, budget) => exclusive(async () => {\n      await admitContext();", 'poll: (events, commandPage, coldPairPage, budget) => exclusive(async () => { const bimTracePoll = events[0]?.kind === "surface-visible"; if (bimTracePoll) console.debug("[BIM archive probe] bridge surface context start"); await admitContext(); if (bimTracePoll) console.debug("[BIM archive probe] bridge surface context returned");'],
   ["await admitWire({ operation: \"poll\", events: wireEvents.map(actorInputWire.event), shape: { maxEffects: budget.maxEffects, maxPatchBytes: budget.maxPatchBytes, maxFrames: budget.maxFrames } });", 'await admitWire({ operation: "poll", events: wireEvents.map(actorInputWire.event), shape: { maxEffects: budget.maxEffects, maxPatchBytes: budget.maxPatchBytes, maxFrames: budget.maxFrames } }); if (bimTracePoll) console.debug("[BIM archive probe] bridge surface wire admitted");'],
   ["result = await reactor.poll(slice);", 'if (bimTracePoll) console.debug("[BIM archive probe] bridge guest poll start"); result = await reactor.poll(slice); if (bimTracePoll) console.debug("[BIM archive probe] bridge guest poll returned");'],
  ] });
  const traceFor = (url: URL) => traces.find(trace => decodeURIComponent(url.pathname).endsWith(trace.suffix));
  await page.route(url => Boolean(traceFor(url)), async route => {
   const response = await route.fetch();
   let body = await response.text();
   const trace = traceFor(new URL(route.request().url()));
   if (!response.ok() || trace === undefined) throw Error("Can't trace the current archive transfer module");
   for (const [site, replacement] of trace.replacements) {
    if (!body.includes(site)) throw Error(`Missing archive trace site in ${trace.suffix}`);
    body = body.replace(site, replacement);
   }
   messages.push(`instrumented ${trace.suffix}`);
   await route.fulfill({ response, body });
  });
 }
 page.on("crash", () => messages.push("page crashed"));
 page.on("close", () => messages.push("page closed"));
 browser.on("disconnected", () => messages.push("browser disconnected"));
 page.on("console", message => {
  const body = message.text();
  if (messages.length < 2048 || message.type() === "error" || body.includes("[BIM archive probe]") || body.includes("[BIM actor stack]")) messages.push(`console ${message.type()}: ${body.slice(0, body.includes("[BIM actor stack]") ? 16384 : 2048)}`);
 });
 page.on("pageerror", error => messages.push(`pageerror: ${error.stack}`));
 page.on("requestfailed", request => messages.push(`requestfailed: ${request.url()} ${request.failure()?.errorText}`));
 page.on("response", response => { if(response.status() >= 400 || /🏬️bim|plugin-modules/u.test(decodeURIComponent(response.url()))) messages.push(`HTTP ${response.status()}: ${decodeURIComponent(response.url())}`); });
 const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
 messages.push(`navigation: ${response?.status()}`);
 for (const delay of configuredDelays ?? (shortTrace ? [5000, 15000] : traceArchive ? [5000, 15000, 40000, 30000] : [5000, 15000, 40000, 60000, 60000])) {
  await page.waitForTimeout(delay);
  const state = await page.evaluate(() => {
    const hops = performance.getEntriesByType("measure").filter((entry): entry is PerformanceMeasure => entry.name.startsWith("semio.hop."));
    const measured = ({ name, duration, detail }: PerformanceMeasure) => ({ name, duration, detail });
    const windows = [...document.querySelectorAll('[data-slot="window"]')].map(window => ({ id: window.id, instances: [...window.querySelectorAll('[data-window-instance-id]')].map(instance => instance.getAttribute("data-window-instance-id")), options: [...window.querySelectorAll("button")].filter(button => button.textContent?.trim() === "Window Options").map(button => ({ id: button.id, expanded: button.getAttribute("aria-expanded") })) }));
    const roles = [...document.querySelectorAll('[data-role][data-app-id]')].map(role => ({ id: role.getAttribute("data-app-id"), role: role.getAttribute("data-role"), active: role.getAttribute("aria-pressed") }));
    return { url: location.href, title: document.title, text: document.body.innerText, roles, windows, canvases: document.querySelectorAll("canvas").length, hops: hops.slice(-100).map(measured), exampleHops: hops.filter(hop => hop.detail?.actionId === "setActiveExample").slice(-40).map(measured), eventTurns: hops.filter(hop => hop.name === "semio.hop.worker.turn" && hop.detail?.events > 0).slice(-40).map(measured) };
  });
  await page.screenshot({path: join(output, `${label}.png`), fullPage: true});
  await writeFile(join(output,`${label}.json`), JSON.stringify({state,messages},null,2));
  console.log(JSON.stringify({url: state.url, title: state.title, text: state.text, roles: state.roles, canvases: state.canvases, hopCount: state.hops.length, errors: messages.filter(x => /pageerror|console error|requestfailed|HTTP [45]/u.test(x))}));
 }

} catch (error) { await writeFile(join(output,`${label}-failure.json`), JSON.stringify({error: String(error), messages},null,2)); console.error(JSON.stringify({error: String(error),messages},null,2)); throw error; } finally { await browser.close(); }
