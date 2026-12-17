/** 📇 Records archive custody events from the exact served host modules during the repeat SVG journey. */
const after = (anchor, expression) => [anchor, `${anchor}\n${expression}`];
const before = (anchor, expression) => [anchor, `${expression}\n${anchor}`];
const event = (name, data = "null") => `console.info("[draw-svg-repeat]", ${JSON.stringify(name)}, JSON.stringify(${data}));`;
const rules = [
  ["selected-file-operations", [
    before("const owner = matches.length", event("selection.match", "{matches: matches.length, instance, current: current()}")),
    before("lease?.finish(started === undefined", event("selection.response", "{instance, started: started !== undefined, operation: String(started?.operation), generation: String(started?.generationValue)}")),
  ]],
  ["document-load-effects", [
    before("const task = core.documentTransferRef.current.trackDocumentTransfer", event("effect.load", "{instance: baseSession.instanceId, current: current(), operation: String(operation?.operation), pack: packBytes.length, spr: sprBytes.length}")),
    before("if (operation !== void 0 && ownedLoad === void 0)", event("effect.admission", "{owned: ownedLoad !== undefined, current: current()}")),
    before("ownedLoad?.finish(loaded);", event("effect.complete", "{loaded, current: current()}")),
  ]],
  ["operation-settle", [
    before("const previous = decisions.get(key);", event("effect.ownership", "{key, current: current(), active: active.size, duplicate: active.has(key), previous: decisions.get(key)?.kind}")),
  ]],
  ["hub-port-and-document-backbone", [
    before("const releaseLoadGate = core.documentLoadGateRef.current.begin", event("archive.ownership", "{instance: instanceId, attached: owned !== undefined, current: current()}")),
    before("const lane = documentAttachmentLane(plugin, instanceId);", event("archive.source-admitted", "{instance: instanceId}")),
    after("const retirement = entry.port?.retire();", `${event("archive.port-retire", "{pending: retirement !== undefined}")}\nvoid retirement?.then(() => { ${event("archive.port-retired")} }, () => { ${event("archive.port-retirement-failed")} });`),
  ]],
  ["archive-transfer", [
    before("const code = decodeFaultFromWire(step.outcome.fault, decodePackValue)?.code;", event("transfer.fault", "{operation: String(host.operation), decoded: decodeFaultFromWire(step.outcome.fault, decodePackValue), message: faultDisplayMessage(step.outcome.fault, decodePackValue)}")),
    after("const seq = step.seq;", `const probeKind = Object.keys(step.command)[0];\nconst probes = (globalThis.drawSvgArchiveTransfers ??= new Map());\nconst probeCount = (probes.get(probeKind) ?? 0) + 1;\nprobes.set(probeKind, probeCount);\nconst probeActive = probeCount <= 8 || probeCount % 10 === 0;\nif (probeActive) ${event("transfer.send", "{seq, kind: probeKind, count: probeCount, operation: String(host.operation)}")}`),
    after("const replyFrames = await this.ledger.send(step.command);", `if (probeActive) ${event("transfer.reply", "{seq, frames: replyFrames.map(value => Object.keys(value)[0])}")}`),
    after("completed = answer.status.completed;", `if (probeActive || (answer.status.state !== "pending" && answer.status.state !== "running")) ${event("transfer.progress", "{seq, state: answer.status.state, completed, total: answer.status.total, ahead: answer.status.ahead}")}`),
  ]],
  ["dialog-origin", [
    before("await lane.replace(owner, exact, async () => {", event("archive.lane-requested", "{exact: exact()}")),
    before("await ports.retired;", event("archive.lane-admitted", "{exact: exact()}")),
    after("await ports.retired;", event("archive.retirement-acknowledged", "{exact: exact()}")),
    before("await ports.load();", event("archive.load-started")),
    after("await ports.load();", event("archive.load-complete")),
  ]],
];
export async function observeRepeatImport(page, report) {
  const events = report.repeatImportCustody = [];
  const rewritten = report.repeatImportInstrumented = {};
  const diagnostics = report.archiveWaitDiagnostics = [];
  const archiveWait = /document load stalled|replacement wait|original return (?:claim denied|origin wait)|\b14w\b/i;
  const collectWait = (source, message) => {
    const text = message.text();
    if (!archiveWait.test(text) || diagnostics.length >= 200) return;
    diagnostics.push({ time: new Date().toISOString(), source, type: message.type(), text: text.slice(0, 8000) });
    console.log("[draw-archive-wait]", text);
  };
  page.on("worker", worker => worker.on("console", message => collectWait("worker", message)));
  page.on("console", message => collectWait("page", message));
  await page.addInitScript(() => { try { localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"); } catch {} });
  page.on("console", message => {
    if (message.text().startsWith("[draw-svg-repeat] ") && events.length < 500) {
      events.push({time: new Date().toISOString(), event: message.text().slice(18)});
      console.log(message.text());
    }
  });
  await page.route("**/*", async route => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname);
    if (!path.endsWith("🟦️.ts")) return route.continue();
    if (path.includes("dialog-origin") && !path.includes("🛂️admission/📄️document")) return route.continue();
    const rule = rules.find(([name]) => path.includes(name));
    if (!rule) return route.continue();
    const response = await route.fetch();
    let source = await response.text();
    const changed = [];
    for (const [anchor, replacement] of rule[1]) {
      if (!source.includes(anchor)) continue;
      source = source.replace(anchor, replacement);
      changed.push(anchor);
    }
    rewritten[path] = changed;
    return changed.length === 0 ? route.fulfill({ response }) : route.fulfill({ response, body: source });
  });
}
