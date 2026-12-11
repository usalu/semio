import type { BrowserContext, Route } from "playwright";

/** 🔬 Instruments one existing browser context before its first navigation. */
export async function installKvhTrace(context: BrowserContext, receiptFix = false) {
  const events: unknown[] = [];
  const patched: Record<string, number> = {};
  const faults: string[] = [];
  let active = true;
await context.exposeBinding("__kvhProbe", (_source, event: unknown) => { if (active) events.push(event); });
await context.addInitScript(() => {
  (window as any).__kvhTrace = (stage: string, value: unknown) => {
    try { void (window as any).__kvhProbe({ stage, at: performance.now(), value: JSON.parse(JSON.stringify(value)) }); }
    catch (error) { void (window as any).__kvhProbe({ stage, at: performance.now(), serializationError: String(error) }); }
  };
});
const handler = async (route: Route) => {
  const path = decodeURIComponent(new URL(route.request().url()).pathname);
  let kind: string | undefined;
  if (path.includes("/📊️Table/") && path.endsWith("/🟦️.tsx")) kind = "table";
  else if (path.includes("/🧭️input-funnel/🚀️program-dispatch/") && path.endsWith("/🟦️.ts")) kind = "dispatch";
  else if (path.includes("/🧭️input-funnel/") && path.endsWith("/🟦️.ts")) kind = "funnel";
  else if (path.includes("/🛫️spawned-session/🟢️request-service-operation/") && path.endsWith("/🟦️.ts")) kind = "retained";
  else if (receiptFix && path.includes("/🔌️PluginRuntime/🚚️handle-turn-drive/") && path.endsWith("/🟦️.ts")) kind = "receipt-fix";
  if (!kind) return route.continue();
  const response = await route.fetch();
  if (!response.ok()) { faults.push(kind + ": HTTP " + response.status()); return route.fulfill({ response }); }
  let body = await response.text();
  const replace = (needle: string, value: string) => {
    const first = body.indexOf(needle);
    if (first < 0 || body.indexOf(needle, first + needle.length) >= 0) throw new Error(kind + ": expected one marker " + needle);
    body = body.slice(0, first) + value + body.slice(first + needle.length);
  };
  try {
    if (kind === "receipt-fix") {
      const marker = 'effect.tag === "load-operation-document"';
      const occurrences = body.split(marker).length - 1;
      if (occurrences !== 7) throw new Error("receipt-fix: expected seven raw-load checks, got " + occurrences);
      body = body.replaceAll(marker, '(effect.tag === "load-operation-document" || (effect.tag === "load-document" && effect.operationOrigin !== void 0))');
    }
    if (kind === "table") replace("function dispatchCellAction(onAction, descriptor, patch) {", "function dispatchCellAction(onAction, descriptor, patch) { if (descriptor.action === 'curationSetCount') window.__kvhTrace('table', {descriptor, patch});");
    if (kind === "funnel") {
      replace('if (!session) return refuse("no-session");', 'if (requestedAction.action === "curationSetCount") window.__kvhTrace("funnel-entry", {hasSession: !!session, origin: entry.provenance.origin, hubGate: hubIdentityGateRef.current}); if (!session) return refuse("no-session");');
      replace("const loadGate = core.documentLoadGateRef.current;", "const loadGate = core.documentLoadGateRef.current; if (action.action === 'curationSetCount') window.__kvhTrace('load-gate', {loading: loadGate.loading(targetSession.pluginId, targetSession.instanceId), deferred: loadGate.deferred(targetSession.pluginId, targetSession.instanceId), verb});");
      replace("const waits = documentLoadWaitPolicyV1(verb, declaredKind, NOTE_SHELL_COMMAND_ACTION_ID);", "const waits = documentLoadWaitPolicyV1(verb, declaredKind, NOTE_SHELL_COMMAND_ACTION_ID); if (action.action === 'curationSetCount') window.__kvhTrace('load-policy', {declaredKind, waits});");
      replace("const directOutcome = await dispatchDirectBrowserActorAction(", "if (action.action === 'curationSetCount') window.__kvhTrace('funnel', {action, actorPresent: actor !== null, dispatchWindowId, expectedDocumentRevision, inputSeq: entry.provenance.inputSeq}); const directOutcome = await dispatchDirectBrowserActorAction(");
      replace("const outcome = directOutcome ?? await dispatchProgramAction(", "if (action.action === 'curationSetCount') window.__kvhTrace('route', {route: directOutcome === undefined ? 'fallback' : 'direct', directOutcome}); const outcome = directOutcome ?? await dispatchProgramAction(");
    }
    if (kind === "dispatch") {
      replace("const guestRefusal = result.outcome ===", "if (action.action === 'curationSetCount') window.__kvhTrace('direct-result', result); const guestRefusal = result.outcome ===");
      replace("const mailboxReason = browserActorActionRefusalReasonV1(actionError);", "if (action.action === 'curationSetCount') window.__kvhTrace('direct-error', {message: String(actionError), fault: actionError?.fault}); const mailboxReason = browserActorActionRefusalReasonV1(actionError);");
      replace("const releaseActionWork = sessionWorkRef.current.begin(", "if (action.action === 'curationSetCount') window.__kvhTrace('fallback-enter', {action, dispatchWindowId, expectedDocumentRevision}); const releaseActionWork = sessionWorkRef.current.begin(");
      replace("const startedOperation = startedTypedOperationV1(response.output);", "if (action.action === 'curationSetCount') window.__kvhTrace('fallback-response', response); const startedOperation = startedTypedOperationV1(response.output);");
      replace("const completion = await awaitOperationSettle(targetSession.instanceId, startedOperation?.operation);", "const completion = await awaitOperationSettle(targetSession.instanceId, startedOperation?.operation); if (action.action === 'curationSetCount') window.__kvhTrace('fallback-completion', completion);");
    }
    if (kind === "retained") {
      replace("result = await retained.actions.dispatchCommand(", "window.__kvhTrace('retained-before', {invocation, instanceId: identity.instanceId, surfaceRevision: store.getRevisionSnapshot()}); result = await retained.actions.dispatchCommand(");
      replace("await publishBrowserActorResult(actor, result, effectOwner,", "window.__kvhTrace('retained-result', {result, surfaceRevision: store.getRevisionSnapshot()}); await publishBrowserActorResult(actor, result, effectOwner,");
      replace("return result;", "window.__kvhTrace('retained-published', {surfaceRevision: store.getRevisionSnapshot()}); return result;");
    }
    patched[kind] = (patched[kind] ?? 0) + 1;
    await route.fulfill({ response, body, headers: { ...response.headers(), "content-length": String(Buffer.byteLength(body)) } });
  } catch (error) {
    faults.push(String(error));
    await route.fulfill({ response });
  }
};
  await context.route("**/*", handler);
  return { events, patched, faults, stop: async () => { active = false; await context.unroute("**/*", handler); } };
}
