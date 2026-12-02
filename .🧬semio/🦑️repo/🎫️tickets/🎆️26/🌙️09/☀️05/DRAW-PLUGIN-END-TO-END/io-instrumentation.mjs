/** 🧭️ Injects bounded browser-only IO observations into served development modules. */
export function instrumentIoModule(path, source) {
  const markers = [];
  const replace = (needle, suffix, label, expected = 1) => {
    const count = source.split(needle).length - 1;
    if (count !== expected) throw Error(`IO instrumentation ${label}: expected ${expected} anchors, found ${count}`);
    source = source.replaceAll(needle, `${needle} ${suffix}`);
    markers.push(label);
  };
  const replacePattern = (pattern, suffix, label) => {
    const matches = [...source.matchAll(pattern)];
    if (matches.length !== 1) throw Error(`IO instrumentation ${label}: expected 1 anchor, found ${matches.length}`);
    source = source.replace(pattern, match => `${match} ${suffix}`);
    markers.push(label);
  };
  if (path.endsWith("request-service-operation/🟦️.ts")) {
    replace("const release = core.sessionWorkRef.current.begin(entry.session.pluginId, entry.session.instanceId, \"typed-operation\");", `globalThis.__ioProbe?.("actor-dispatch", {invocation, address: invocation.address, args: invocation.arguments, role: entry.session.app.role, viewRole: viewState.role, inputSeq});`, "actor-dispatch");
    replace("}, invocation, viewState);", `globalThis.__ioProbe?.("actor-result", {address: invocation.address, outcome: result.outcome, reason: result.reason, commit: result.commit, mutationCount: result.mutationCount, hostEffects: result.hostEffects.length, historyPatches: result.historyPatches.length});`, "actor-result");
    replace("const effects = decodeBrowserActorHostEffectsV1(result.hostEffects);", `globalThis.__ioProbe?.("actor-effects", {actionId, effects: effects.map(effect => Object.keys(effect))});`, "actor-effects");
  } else if (path.endsWith("program-dispatch/🟦️.ts")) {
    const guard = 'if (["exportDocument", "importSvg", "importImage"].includes(action.action) || ["exportDocument", "importSvg", "importImage"].includes(action.commandAddress?.commandId))';
    const identity = "action: action.action, commandId: action.commandAddress?.commandId, inputSeq: entry.provenance.inputSeq, pluginId: targetSession.pluginId, instanceId: targetSession.instanceId";
    replace('const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");',
      `${guard} globalThis.__ioProbe?.("program-dispatch", {${identity}, origin: entry.provenance.origin, args: action.action === "exportDocument" || action.commandAddress?.commandId === "exportDocument" ? action.args : undefined, role: targetSession.app.role, viewRole: dispatchViewState.role});`, "program-dispatch");
    replace("const startedOperation = startedTypedOperationV1(response.output);",
      `${guard} globalThis.__ioProbe?.("program-start", {${identity}, operation: startedOperation, effects: response.requestedEffects?.map(effect => Object.keys(effect))});`, "program-start");
    const settle = /const (completion\d*) = await awaitOperationSettle\(targetSession\.instanceId, startedOperation\?\.operation\);/g;
    if ([...source.matchAll(settle)].length !== 2) throw Error("IO instrumentation program-settle: expected two anchors");
    source = source.replaceAll(settle, (match, variable) => `${match} ${guard} globalThis.__ioProbe?.("program-settle", {${identity}, operation: startedOperation?.operation, completed: ${variable} !== null, settlementOperation: ${variable}?.operation, revision: ${variable}?.revision, fault: ${variable}?.fault?.fault?.code});`);
    markers.push("program-settle");
    replace("let outcome;",
      `${guard} globalThis.__ioProbe?.("program-error", {${identity}, code: actionError?.fault?.code, message: actionError instanceof Error ? actionError.message : String(actionError)});`, "program-error");
  } else if (path.endsWith("operation-subscriptions/🟦️.ts")) {
    replace("return plugin.subscribeOperationCompletions(target.instanceId, (completion) => {", `globalThis.__ioProbe?.("operation-completion", {instanceId: target.instanceId, operation: completion.operation, revision: completion.revision, fault: completion.fault?.fault?.code, effects: completion.requestedEffects.map(effect => typeof effect === "string" ? effect : Object.keys(effect))});`, "operation-completion");
    replace("const unsubscribeOperations = plugin.subscribeOperationProgress(target.instanceId, (progress) => {", `globalThis.__ioProbe?.("operation-progress", progress);`, "operation-progress");
  } else if (path.endsWith("handle-turn-drive/🟦️.ts")) {
    replacePattern(/const routeHostEffects = [^\n]+ => effects\.filter\(\(?effect\)? => \{/g, `if (effect.tag === "download-media-export") globalThis.__ioProbe?.("download-wire-route", {instanceId, route, operation: effect.val?.data, stack: new Error().stack?.split("\\n").slice(1, 6)});`, "download-wire-route");
    replacePattern(/const cancelsRunningOperation = \(actionId(?:: string \| null)?\)(?:: boolean)? => actionId === OPERATION_CANCELLATION_ACTION_ID;/g, "const __ioExportInstances = new Map();", "turn-probe-state");
    replace("const inspected = inspectEncodedAppCommand(events);", `const __ioExport = inspected.actionId === "exportDocument"; if (__ioExport) { __ioExportInstances.set(instanceId, {sequence: inspected.seq, drains: 0}); globalThis.__ioProbe?.("export-ingress-start", {instanceId, actorId, action: inspected.actionId, sequence: inspected.seq, operation: inspected.operation}); }`, "export-ingress-start");
    replace("let lastObservableMs = performance.now();", "let __ioTimerCount = 0; let __ioTimerPoll = false; let __ioTimerTrace = false; let __ioBurstLogged = false;", "export-timer-state");
    const timer = /else\s+await new Promise(?:<void>)?\(\(resolve\) => setTimeout\(resolve, lastTurnStatus === \"more-work\" \? Math\.min\(COMMAND_CONTINUATION_BACKOFF_MAX_MS, COMMAND_CONTINUATION_PAUSE_MS \* 2 \*\* Math\.min\(4, Math\.floor\(\(quietMs - COMMAND_CONTINUATION_BURST_MS\) \/ (?:5_000|5e3|5000)\)\)\) : COMMAND_CONTINUATION_PAUSE_MS\)\);/g;
    const timed = `else { const __ioDelay = lastTurnStatus === "more-work" ? Math.min(COMMAND_CONTINUATION_BACKOFF_MAX_MS, COMMAND_CONTINUATION_PAUSE_MS * 2 ** Math.min(4, Math.floor((quietMs - COMMAND_CONTINUATION_BURST_MS) / 5_000))) : COMMAND_CONTINUATION_PAUSE_MS; const __ioTimer = ++__ioTimerCount; __ioTimerPoll = true; const __ioBurst = lastTurnStatus === "more-work" && quietMs >= COMMAND_CONTINUATION_BURST_MS && !__ioBurstLogged; if (__ioBurst) __ioBurstLogged = true; __ioTimerTrace = __ioTimer <= 4 || __ioBurst; const __ioAt = performance.now(); if (__ioExport && __ioTimerTrace) globalThis.__ioProbe?.("export-timer-scheduled", {instanceId, sequence: inspected.seq, continuation: continuations, quietMs, delayMs: __ioDelay, status: lastTurnStatus, ingress: terminal}); await new Promise((resolve) => setTimeout(resolve, __ioDelay)); if (__ioExport && __ioTimerTrace) globalThis.__ioProbe?.("export-timer-fired", {instanceId, sequence: inspected.seq, continuation: continuations, delayMs: __ioDelay, elapsedMs: performance.now() - __ioAt}); }`;
    if ([...source.matchAll(timer)].length !== 1) throw Error("IO instrumentation export-timer: expected one anchor");
    source = source.replace(timer, timed); markers.push("export-timer");
    replace("const continued = await submitTurn(actorId, acknowledgements, { activation });", `if (__ioExport && __ioTimerPoll && __ioTimerTrace) globalThis.__ioProbe?.("export-timer-poll", {instanceId, sequence: inspected.seq, continuation: continuations, status: wireTurnStatusTag(continued.status), ingress: continued.commandIngress?.tag, effects: continued.effects.length, patches: continued.uiPatches.length}); __ioTimerPoll = false;`, "export-timer-poll");
    replace('stage = "settling the acknowledged turns";', `if (__ioExport) globalThis.__ioProbe?.("export-ingress-complete", {instanceId, sequence: inspected.seq, operation: inspected.operation});`, "export-ingress-complete");
    replacePattern(/const drainingInstances = (?:\/\*\s*@__PURE__\s*\*\/\s*)?new Set(?:<number>)?\(\);/g, "let __ioDrainSequence = 0;", "export-drain-state");
    replace("drainingInstances.add(instanceId);", `const __ioDrain = ++__ioDrainSequence; let __ioDrainPolls = 0; const __ioRun = __ioExportInstances.get(instanceId); const __ioTraceDrain = __ioRun && ++__ioRun.drains <= 8; if (__ioTraceDrain) globalThis.__ioProbe?.("export-drain-start", {instanceId, sequence: __ioRun.sequence, drain: __ioDrain});`, "export-drain-start");
    replacePattern(/const frames(?:: Uint8Array\[\])? = \[\];\s*const leftover = pendingCompletionEffects\.get\(instanceId\) \?\? \[\];/g, `const __ioEffects = __ioRun ? settled.effects.filter(effect => /download|operation-completed/.test(effect.tag)).map(effect => effect.tag) : []; if ((__ioTraceDrain && ++__ioDrainPolls <= 4) || __ioEffects.length) globalThis.__ioProbe?.("export-drain-poll", {instanceId, sequence: __ioRun.sequence, drain: __ioDrain, poll: __ioDrainPolls, status: wireTurnStatusTag(settled.status), nextWake: settled.nextWake, effects: __ioEffects});`, "export-drain-poll");
    replace('if (outcome.stopped === "idle" && outcome.nextWake !== null && live()) {', `if (__ioTraceDrain) globalThis.__ioProbe?.("export-drain-wake", {instanceId, sequence: __ioRun.sequence, drain: __ioDrain, outcome});`, "export-drain-wake");
    replace("} while (rearmedDrains.has(instanceId) && live());", `if (__ioTraceDrain) globalThis.__ioProbe?.("export-drain-stop", {instanceId, sequence: __ioRun.sequence, drain: __ioDrain, rearmed: rearmedDrains.has(instanceId), live: live()});`, "export-drain-stop");
  } else if (path.endsWith("host-effects/🟦️.ts")) {
    replace("const effectOrigin = effectOwner.presentation;", `if (effects.some(effect => typeof effect === "object" && effect !== null && "downloadMediaExport" in effect)) globalThis.__ioProbe?.("host-download-effects", {instanceId: baseSession.instanceId, current: isCurrentEffectOwner(effectOwner), effects: effects.map(effect => typeof effect === "string" ? effect : Object.keys(effect))});`, "host-download-effects");
  } else if (path.endsWith("export-effects/🟦️.ts")) {
    replace("const { filename, mimeType, data, encoding } = effect.downloadMediaExport;", `globalThis.__ioProbe?.("download-effect", {filename, mimeType, encoding, dataLength: data?.length});`, "download-effect");
    replace("const chunk = await read(operationId);", `globalThis.__ioProbe?.("download-chunk", {operationId, bytes: chunk?.byteLength ?? null});`, "download-chunk");
    replace("await sink.close();", `globalThis.__ioProbe?.("download-sink-closed", {name, type});`, "download-sink-closed");
    replace("downloadMediaExport(filename, mimeType, data, encodingText);", `globalThis.__ioProbe?.("download-inline-delivered", {filename, mimeType, encoding: encodingText});`, "download-inline-delivered");
  } else if (path.endsWith("typed-result/🟦️.ts")) {
    const custody = 'if (page.lane === 9) this.retainDownload(page.token, page.payload);';
    if (source.includes(custody)) {
      replace(custody, `if (page.lane === 9) globalThis.__ioProbe?.("download-metadata-page", {receiver: page.token.receiver, operation: page.token.operation, generation: page.token.generation, sequence: page.token.sequence, call: call.label, custody: true});`, "download-metadata-page");
    } else {
      replacePattern(/const metadata(?:: unknown)? = JSON\.parse\(new TextDecoder\(\)\.decode\(page\.payload\)\);/g, `globalThis.__ioProbe?.("download-metadata-page", {receiver: page.token.receiver, operation: page.token.operation, generation: page.token.generation, sequence: page.token.sequence, call: call?.label, filename: metadata?.[0]});`, "download-metadata-page");
    }
  }
  return { source, markers };
}
