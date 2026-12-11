import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import type { BrowserContext, Page, Route } from "playwright";

/** 🔬 Arms a bounded, attempt-bound diagnostic before the existing journey navigates. */
export async function managedKvhTrace(context: BrowserContext, page: Page, language: string, url: string) {
  const attempts = ["react-kvh-retained-volume-dec11", "react-hub-rejoined-dec11"];
  const root = join(import.meta.dir, "🗑️generated");
  const artifacts = resolve(process.env.JOURNEY_ARTIFACTS ?? "");
  const directory = dirname(dirname(artifacts));
  let binding: Record<string, unknown>;
  try {
    if (language !== "en") return undefined;
    const bytes = readFileSync(join(directory, "ready.json"));
    const ready = JSON.parse(bytes.toString("utf8"));
    const lease = ready.lease;
    if (dirname(directory) !== root || !/^managed-[0-9]+$/.test(basename(directory)) || artifacts !== join(directory, "journeys", "journey") ||
      lease.variant !== "sourcing" || lease.profile !== "prototype" || lease.state !== "serving" ||
      !Number.isSafeInteger(lease.pid) || lease.pid <= 0 || !Number.isSafeInteger(lease.startedAtMs) || lease.startedAtMs <= 0 ||
      typeof lease.owner !== "string" || !lease.owner || new URL(url).origin !== lease.origin ||
      !/^[0-9a-f]{64}$/.test(ready.sourceCutDigest) || !/^[0-9a-f]{64}$/.test(ready.ingressSha256) ||
      ready.receipt?.variant !== "sourcing" || ready.receipt?.profile !== "prototype" ||
      !Array.isArray(ready.receipt.plugins) || ready.receipt.plugins.length !== 4 ||
      ["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"].some(id => ready.receipt.plugins.filter((plugin: any) => plugin.pluginId === id && /^[0-9a-f]{64}$/.test(plugin.artifactSha256) && /^[0-9a-f]{64}$/.test(plugin.sourceContentSha256)).length !== 1)) return undefined;
    const { systemAncestryV1 } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
    const ancestry = systemAncestryV1(process.platform, lease.pid, 32);
    if (!ancestry.some((row: { pid: number; started: string }) => row.pid === lease.pid && row.started)) return undefined;
    const match = attempts.flatMap(attempt => {
      try {
        const marker = JSON.parse(readFileSync(join(root, attempt + "-trace-optin.json"), "utf8"));
        if (marker.purpose !== "kvh-actor-baseline-v1" || marker.attempt !== attempt || marker.enabled !== true) return [];
        const fresh = attempt === "react-hub-rejoined-dec11" && marker.sourceCutDigest === null;
        if (!fresh && ready.sourceCutDigest !== marker.sourceCutDigest) return [];
        const ownerPid = Number(readFileSync(join(root, attempt, "owner.pid"), "utf8").trim());
        if (!Number.isSafeInteger(ownerPid) || ownerPid <= 1) return [];
        const owner = ancestry.find((row: { pid: number; started: string }) => row.pid === ownerPid);
        return owner?.started ? [{ attempt, ownerPid, ownerStarted: owner.started }] : [];
      } catch { return []; }
    });
    if (match.length !== 1) return undefined;
    process.kill(match[0].ownerPid, 0);
    process.kill(lease.pid, 0);
    binding = { ...match[0], sourceCutDigest: ready.sourceCutDigest, ingressSha256: ready.ingressSha256, readySha256: createHash("sha256").update(bytes).digest("hex"), lease, activation: ready.receipt };
  } catch { return undefined; }
  const patched: Record<string, number> = {};
  const faults: string[] = [];
  const consoleTail: { type: string; text: string }[] = [];
  let active = true;
  page.on("console", message => {
    if (!active) return;
    const text = message.text();
    if (!/\[TRACE\]|\[stallprobe\]|interactive-job|host-receipt|plugin\.command/u.test(text)) return;
    consoleTail.push({ type: message.type(), text: text.slice(0, 1800) });
    if (consoleTail.length > 256) consoleTail.shift();
  });
  await context.addInitScript(() => {
    try { if (sessionStorage.getItem("__managedKvhDiagnosticsStarted") !== "1") { sessionStorage.setItem("__managedKvhDiagnosticsStarted", "1"); localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } } catch { }
    const state = { enabled: false, counts: {} as Record<string, number>, first: [] as unknown[], tail: [] as unknown[] };
    (window as any).__managedKvh = state;
    (window as any).__managedKvhNote = (stage: string, value: unknown) => {
      if (!state.enabled) return;
      try {
        const safe = JSON.parse(JSON.stringify(value, (_key, item) => typeof item === "bigint" ? item.toString() : item));
        const record = { stage, at: performance.now(), value: safe };
        state.counts[stage] = (state.counts[stage] ?? 0) + 1;
        if (state.first.length < 48) state.first.push(record);
        state.tail.push(record);
        if (state.tail.length > 48) state.tail.shift();
      } catch { state.counts.serializationError = (state.counts.serializationError ?? 0) + 1; }
    };
  });
  const handler = async (route: Route) => {
    const requestUrl = new URL(route.request().url());
    if (requestUrl.origin !== new URL(url).origin) return route.continue();
    const path = decodeURIComponent(requestUrl.pathname);
    let kind: string | undefined;
    if (path.includes("/📊️Table/") && path.endsWith("/🟦️.tsx")) kind = "table";
    else if (path.includes("/🧭️input-funnel/🚀️program-dispatch/") && path.endsWith("/🟦️.ts")) kind = "dispatch";
    else if (path.includes("/🧭️input-funnel/") && path.endsWith("/🟦️.ts")) kind = "funnel";
    else if (path.endsWith("/🔌️PluginRuntime/🧵️turn-dispatch/actor-timers.ts")) kind = "timer-owner";
    else if (path.includes("/🔌️PluginRuntime/🚚️handle-turn-drive/") && path.endsWith("/🟦️.ts")) kind = "turn";
    else if (path.includes("/🔌️PluginRuntime/🔗️channel-adapter/") && path.endsWith("/🟦️.ts")) kind = "channel";
    else if (path.includes("/🏛️ShellHost/🧩️shell-core-state/") && path.endsWith("/🟦️.ts")) kind = "waiter";
    if (!kind) return route.continue();
    try {
      const response = await route.fetch();
      if (response.status() === 304) return route.fulfill({ response });
      if (!response.ok()) { faults.push(kind + ": HTTP " + response.status()); return route.fulfill({ response }); }
      let body = await response.text();
      const replace = (needle: string, replacement: string) => {
        const at = body.indexOf(needle);
        if (at < 0 || body.indexOf(needle, at + needle.length) >= 0) throw new Error(kind + ": expected one marker " + needle);
        body = body.slice(0, at) + replacement + body.slice(at + needle.length);
      };
      if (kind === "table") replace("function dispatchCellAction(onAction, descriptor, patch) {", "function dispatchCellAction(onAction, descriptor, patch) { if (descriptor.action === 'curationSetCount') window.__managedKvhNote('table', {descriptor, patch});");
      if (kind === "funnel") {
        replace("const directOutcome = await dispatchDirectBrowserActorAction(", "if (action.action === 'curationSetCount') window.__managedKvhNote('funnel', {action, actorPresent: actor !== null, dispatchWindowId, expectedDocumentRevision}); const directOutcome = await dispatchDirectBrowserActorAction(");
        replace("const outcome = directOutcome ?? await dispatchProgramAction(", "if (action.action === 'curationSetCount') window.__managedKvhNote('route', {route: directOutcome === undefined ? 'fallback' : 'direct', directOutcome}); const outcome = directOutcome ?? await dispatchProgramAction(");
      }
      if (kind === "dispatch") {
        replace("const releaseActionWork = sessionWorkRef.current.begin(", "if (action.action === 'curationSetCount') window.__managedKvhNote('fallback-enter', {action, dispatchWindowId, expectedDocumentRevision}); const releaseActionWork = sessionWorkRef.current.begin(");
        replace("const startedOperation = startedTypedOperationV1(response.output);", "if (action.action === 'curationSetCount') window.__managedKvhNote('fallback-admitted', {output: response.output, uiScope: response.uiScope, mutations: response.mutations?.length, effects: response.requestedEffects?.length}); const startedOperation = startedTypedOperationV1(response.output);");
        replace("const completion = await awaitOperationSettle(targetSession.instanceId, startedOperation?.operation);", "const completion = await awaitOperationSettle(targetSession.instanceId, startedOperation?.operation); if (action.action === 'curationSetCount') window.__managedKvhNote('fallback-settled', completion);");
      }
      if (kind === "timer-owner") replace("const receiver = receivers.get(actorId);", "const receiver = receivers.get(actorId); const observed = turn.effects.filter(effect => effect.tag === 'set-timer'); if (observed.length) window.__managedKvhNote('timer-effect', {actorId, receiver: receiver !== undefined, timers: observed.map(effect => effect.val)});");
      if (kind === "turn") {
        try {
          replace("const deliverTimer = async (instanceId, actorId, activation, id) => {", "const deliverTimer = async (instanceId, actorId, activation, id) => { window.__managedKvhNote('timer-delivery-start', {instanceId, actorId, id});");
          const timerSettled = 'for (const effect of routeHostEffects(instanceId, settled.effects, port ?? undefined, "timer")) {';
          replace(timerSettled, "window.__managedKvhNote('timer-delivery-settled', {instanceId, actorId, id, status: wireTurnStatusTag(settled.status), nextWake: settled.nextWake, effects: settled.effects.map(effect => effect.tag)}); " + timerSettled);
        } catch (error) { faults.push(String(error)); }

        replace("const outFrames = [];", "window.__managedKvhNote('command-settled', {instanceId, action: inspected.actionId, status: wireTurnStatusTag(result.status), nextWake: result.nextWake, effects: result.effects.length}); const outFrames = [];");
        replace("turnOutcomes.push({ instanceId, frames: outFrames });", "window.__managedKvhNote('command-frames', {instanceId, frames: outFrames.map(frame => ({length: frame.length, prefix: Array.from(frame.slice(0, 24))}))}); turnOutcomes.push({ instanceId, frames: outFrames });");
        replace("return { status: settled.status, nextWake: settled.nextWake };", "window.__managedKvhNote('drain-turn', {instanceId, status: wireTurnStatusTag(settled.status), nextWake: settled.nextWake, effects: settled.effects.length, frames: frames.map(frame => ({length: frame.length, prefix: Array.from(frame.slice(0, 24))}))}); return { status: settled.status, nextWake: settled.nextWake };");
        const errorMarker = "turnOutcomes.push({ instanceId, error });";
        if (body.split(errorMarker).length - 1 !== 4) throw new Error("turn: expected four error delivery sites");
        body = body.replaceAll(errorMarker, "window.__managedKvhNote('turn-error', {instanceId, error: String(error)}); turnOutcomes.push({ instanceId, error });");
      }
      if (kind === "channel") replace("const terminalOutput = takeTypedOperationTerminalOutputV1(instanceId);", "window.__managedKvhNote('channel-completed', {instanceId, operation: completion.operation, revision: completion.revision, uiScope: completion.uiScope}); const terminalOutput = takeTypedOperationTerminalOutputV1(instanceId);");
      if (kind === "waiter") {
        replace("const key = operationSettleKeyV1(instanceId, operation);", "window.__managedKvhNote('waiter-enter', {instanceId, operation}); const key = operationSettleKeyV1(instanceId, operation);");
        replace("const timer = setTimeout(() => {", "const timer = setTimeout(() => { window.__managedKvhNote('waiter-timeout', {instanceId, operation});");
        replace("settlers.set(key, (completion) => {", "settlers.set(key, (completion) => { window.__managedKvhNote('waiter-completed', {instanceId, operation, completion});");
      }
      patched[kind] = (patched[kind] ?? 0) + 1;
      await route.fulfill({ response, body, headers: { ...response.headers(), "content-length": String(Buffer.byteLength(body)) } });
    } catch (error) {
      faults.push(String(error));
      await route.continue().catch(() => undefined);
    }
  };
  await context.route("**/*", handler);
  return {
    start: async () => { await page.evaluate(() => { (window as any).__managedKvh.enabled = true; }); },
    finish: async (before: unknown, after: unknown) => {
      const trace = await page.evaluate(() => { const state = (window as any).__managedKvh; state.enabled = false; try { localStorage.removeItem("SEMIO_RUNTIME_DIAGNOSTICS"); } catch { } return state; }).catch(error => ({ error: String(error) }));
      active = false;
      await context.unroute("**/*", handler).catch(() => undefined);
      let readyStable = false, ownerStable = false;
      try { readyStable = createHash("sha256").update(readFileSync(join(directory, "ready.json"))).digest("hex") === binding.readySha256; } catch { }
      try {
        const { systemAncestryV1 } = await import(join(process.cwd(), "🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
        const lease = binding.lease as { pid: number };
        ownerStable = systemAncestryV1(process.platform, lease.pid, 32).some((row: { pid: number; started: string }) => row.pid === binding.ownerPid && row.started === binding.ownerStarted);
      } catch { }
      try { writeFileSync(join(directory, "react-kvh-actor-baseline.json"), JSON.stringify({ diagnostic: true, binding, readyStable, ownerStable, before, after, patched, faults, consoleTail, trace }, null, 2)); } catch { }
    },
  };
}
