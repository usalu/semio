/** 🎯️ Instruments a single browser response without modifying the product modules. */
export function instrumentCameraModule(path, source) {
  const markers = [];
  const replace = (needle, suffix, label, expected = 1) => {
    const count = source.split(needle).length - 1;
    if (count !== expected) throw Error(`camera instrumentation ${label}: expected ${expected}, found ${count}`);
    source = source.replace(needle, `${needle} ${suffix}`);
    markers.push(label);
  };
  if (path.endsWith("🖱️shell-actions/🟦️.ts")) {
    replace("const entry = ledger.issue(requested, { windowId: requestedWindowId ?? activeWindowIdRef.current ?? null, origin: requested.provenance?.origin ?? \"user\" });", `globalThis.__cameraProbe?.("ledger-issued", {action: requested.action, commandAddress: requested.commandAddress, requestedProvenance: requested.provenance, provenance: entry.provenance});`, "ledger-issued");
    replace("const outcome = inputRefusedV1(entry.provenance.inputSeq, reason, detail, diagnostic, draftDisposition);", `globalThis.__cameraProbe?.("ledger-refused", {action: entry.action, provenance: entry.provenance, outcome});`, "ledger-refused");
    replace("const outcome = inputAppliedV1(entry.provenance.inputSeq, commit);", `globalThis.__cameraProbe?.("ledger-applied", {action: entry.action, provenance: entry.provenance, outcome});`, "ledger-applied");
  } else if (path.endsWith("🧭️input-funnel/🟦️.ts")) {
    replace("const loadGate = core.documentLoadGateRef.current;", `globalThis.__cameraProbe?.("funnel-before-gate", {action: action.action, commandAddress: action.commandAddress, provenance: entry.provenance, pluginId: targetSession.pluginId, instanceId: targetSession.instanceId, dispatchWindowId, dispatchWindow: (baseDispatchViewState.windowInstances ?? []).find(instance => instance.id === dispatchWindowId) ?? null, loading: loadGate.loading(targetSession.pluginId, targetSession.instanceId), cancelling: loadGate.cancelling(targetSession.pluginId, targetSession.instanceId), deferred: loadGate.deferred(targetSession.pluginId, targetSession.instanceId)});`, "funnel-before-gate");
  } else if (path.endsWith("🚀️program-dispatch/🟦️.ts")) {
    replace("if (directBrowserActor !== null) {", `globalThis.__cameraProbe?.("actor-dispatch", {action: action.action, commandAddress: action.commandAddress, inputSeq, inputOrigin, pluginId: targetSession.pluginId, instanceId: targetSession.instanceId, loading: core.documentLoadGateRef.current.loading(targetSession.pluginId, targetSession.instanceId)});`, "actor-dispatch");
    replace("const guestRefusal = result.outcome === \"rejected\" ? guestRefusalFaultV1(result.reason) : null;", `globalThis.__cameraProbe?.("actor-result", {action: action.action, commandAddress: action.commandAddress, inputSeq, inputOrigin, pluginId: targetSession.pluginId, instanceId: targetSession.instanceId, loading: core.documentLoadGateRef.current.loading(targetSession.pluginId, targetSession.instanceId), cancelling: core.documentLoadGateRef.current.cancelling(targetSession.pluginId, targetSession.instanceId), outcome: result.outcome, reason: result.reason, guestRefusal, commit: result.commit});`, "actor-result");
    replace("} catch (actionError) {", `globalThis.__cameraProbe?.("actor-error", {action: action.action, inputSeq, inputOrigin, pluginId: targetSession.pluginId, instanceId: targetSession.instanceId, loading: core.documentLoadGateRef.current.loading(targetSession.pluginId, targetSession.instanceId), error: String(actionError), fault: actionError?.fault});`, "actor-error", 2);
    const settle = /const (completion\d*) = await awaitOperationSettle\(targetSession\.instanceId, startedOperation\?\.operation\);/g;
    if ([...source.matchAll(settle)].length !== 2) throw Error("camera instrumentation generic-settlement: expected two anchors");
    source = source.replaceAll(settle, (match, variable) => `${match} globalThis.__cameraProbe?.("generic-settlement", {action: action.action, provenance: entry.provenance, pluginId: targetSession.pluginId, instanceId: targetSession.instanceId, loading: core.documentLoadGateRef.current.loading(targetSession.pluginId, targetSession.instanceId), operation: String(startedOperation?.operation), completion: ${variable}});`);
    markers.push("generic-settlement");
  } else if (path.endsWith("⏳️document-load-gate/🟦️.ts")) {
    replace("slot.loads += 1;", `globalThis.__cameraProbe?.("load-begin", {pluginId, instanceId, loads: slot.loads, loading: slot.loads > 0});`, "load-begin");
    replace("slot.loads -= 1;", `globalThis.__cameraProbe?.("load-release", {pluginId, instanceId, loads: slot.loads, loading: slot.loads > 0});`, "load-release");
    replace("stopping.add(id);", `globalThis.__cameraProbe?.("load-cancelling", {pluginId, instanceId, loading: slots.has(id)});`, "load-cancelling");
  }
  return { source, markers };
}
