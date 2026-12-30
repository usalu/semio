/** 💊️ One boot of the 3D editor for 60 s, or with `--drag` one 2D Demo boot, one Width drag and 50 s, that names what the preview still waits for. With `--drag` the verdict also lists effects a worker emitted that no message ever carried back (`neverSent`), extension calls without an answer, the gate's console lines and the last messages before the silence. It records every flowEvalTick / flowEvalResolve / flowTessellateResolve message with window id, delay and refusal, every extension invocation with its answer or none, and the pill, notice and `data-status-json` with timestamps: `pill-trace.mjs <out.jsonl> [--example=name] [--seconds=60]`; serve on 127.0.0.1:6199. */
import { writeFileSync } from "node:fs";
import { base, open } from "./matrix-browser.mjs";
import { why } from "./pill-why.mjs";
const [out, ...rest] = process.argv.slice(2);
const option = (name) => rest.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);
const example = option("example");
const drag = rest.includes("--drag");
const seconds = Number(option("seconds") ?? (drag ? 50 : 60));

const probe = () => {
  const started = performance.now();
  const at = () => Math.round(performance.now() - started);
  const trace = (window.__pill = { messages: [], pill: [], dropped: 0, mark: null, rows: [], collapsed: {}, shed: 0, draw: [] });
  const open_ = new Map(), drawReqs = new Set();
  const hex = (value) => { const bytes = value instanceof Uint8Array ? value : value instanceof ArrayBuffer ? new Uint8Array(value) : ArrayBuffer.isView(value) ? new Uint8Array(value.buffer, value.byteOffset, value.byteLength) : Array.isArray(value) && typeof value[0] === "number" ? Uint8Array.from(value) : null; return bytes ? { length: bytes.length, text: printable(bytes), hex: Array.from(bytes.subarray(0, 20000), (b) => b.toString(16).padStart(2, "0")).join("") } : null; };
  const payloads = (value, depth = 0, into = []) => { const found_ = hex(value); if (found_) into.push(found_); else if (value && typeof value === "object" && depth < 7) for (const entry of Object.values(value).slice(0, 48)) payloads(entry, depth + 1, into); return into; };
  window.__pillMark = () => {
    trace.mark = at();
    const from = trace.mark - 2000;
    trace.rows = trace.rows.filter((row) => (row.lastAt ?? row.t) >= from);
    trace.messages = trace.messages.filter((message) => message.t >= from);
    trace.collapsed = {};
    open_.clear();
    return trace.mark;
  };
  const actions = ["flowEvalTick", "flowEvalResolve", "flowTessellateResolve", "toolRunStart", "toolRunAbort", "setActiveExample", "setContributions", "flowEvalRelease", "flowEvalCancel", "halted"];
  const words = new RegExp(`${actions.join("|")}|invokeExtension|invoke-extension|dispatchAction|dispatch-action|tessellate|evaluate|readScene|interactive-job\\.[a-z-]*|extension\\.[a-z-]+|command-unmeasurable|retains another|stale immutable document root|command-pending|resume\\W{1,4}true|no retained owner`, "g");
  let found = new Set();
  const note = (text) => { for (const match of text.matchAll(words)) found.add(match[0]); return text; };
  const printable = (bytes) => new TextDecoder("utf-8", { fatal: false }).decode(bytes.slice(0, 4000000)).replace(/[^\x20-\x7e\u00c0-\u024f]+/g, " ");
  const plain = (value, depth = 0) => {
    if (value == null || typeof value === "number" || typeof value === "boolean") return value;
    if (typeof value === "bigint") return `${value}n`;
    if (typeof value === "string") { note(value); return value.length > 600 ? `${value.slice(0, 600)}…` : value; }
    if (value instanceof ArrayBuffer) value = new Uint8Array(value);
    if (ArrayBuffer.isView(value)) return `bytes(${value.byteLength}) ${note(printable(new Uint8Array(value.buffer, value.byteOffset, value.byteLength))).slice(0, 700)}`;
    if (depth > 9) return "…";
    if (Array.isArray(value)) return value.slice(0, 64).map((entry) => plain(entry, depth + 1));
    if (value instanceof Map) return plain(Object.fromEntries(value), depth);
    if (typeof value === "object") return Object.fromEntries(Object.entries(value).slice(0, 48).map(([key, entry]) => [key, plain(entry, depth + 1)]));
    return typeof value;
  };
  const bytesText = (value) => value == null ? "" : typeof value === "string" ? value : value instanceof ArrayBuffer ? printable(new Uint8Array(value)) : ArrayBuffer.isView(value) ? printable(new Uint8Array(value.buffer, value.byteOffset, value.byteLength)) : Array.isArray(value) && typeof value[0] === "number" ? printable(Uint8Array.from(value)) : "";
  const deepText = (value, depth = 0) => {
    const own = bytesText(value);
    if (own) return own;
    if (depth > 6 || value == null || typeof value !== "object") return "";
    return Object.values(value).slice(0, 48).map((entry) => deepText(entry, depth + 1)).join(" ");
  };
  const named = (text) => ["flowEvalTick", "flowEvalResolve", "flowTessellateResolve", "flowEvalRelease", "toolRunStart", "toolRunAbort", "toolRunFinalize", "toolRunPause", "toolRunStep", "setActiveExample"].filter((name) => text.includes(name));
  const windowOf = (text) => text.match(/(?:flowEvalTick|flowEvalResolve|flowTessellateResolve|flowEvalRelease)\W+([a-z0-9]+(?:-[a-z0-9]+)+)/)?.[1] ?? text.match(/window(?:Id|_id)\W{1,12}([A-Za-z0-9][A-Za-z0-9:_.\-]{2,60})/)?.[1] ?? null;
  const str = (value) => value == null ? null : String(value);
  const summary = (direction, worker, data) => {
    const value = data?.value;
    const results = Array.isArray(value) ? value : [value];
    const effects = results.flatMap((result) => (Array.isArray(result?.effects) ? result.effects : []).map((effect) => {
      const val = effect?.val ?? {}, tag = effect?.tag ?? Object.keys(effect ?? {})[0] ?? null, text = deepText(val);
      const row = { tag, req: str(val.req), capability: val.params?.capability ?? val.capability ?? null, window: null };
      if (/dispatch/i.test(tag ?? "")) Object.assign(row, { action: val.action ?? named(text)[0] ?? null, delayMs: str(val.delayMs ?? val["delay-ms"]), window: windowOf(text) });
      else if (/send-message/i.test(tag ?? "")) Object.assign(row, { bytes: text.length, says: text.match(/toolRun\.[a-z-]+|[a-z.-]*(?:rejected|refused|faulted|busy|stale)[a-z .-]{0,40}/i)?.[0] ?? null, names: named(text) });
      else if (/respond/i.test(tag ?? "")) Object.assign(row, { says: text.match(/extension\.[a-z-]+|no retained owner|refused[^"]{0,40}/i)?.[0] ?? null });
      return row;
    }));
    const events = (Array.isArray(data?.events) ? data.events : []).map((event) => ({ kind: event?.kind ?? null, req: str(event?.payload?.req), capability: event?.payload?.params?.capability ?? null }));
    const page = data?.commandPage ? bytesText(data.commandPage.bytes) : "";
    const first = results[0];
    const row = {
      t: at(), direction, worker, actor: data?.actorId ?? null, requestId: data?.requestId ?? null, kind: data?.kind ?? null,
      status: results.map((result) => result?.status?.tag).filter(Boolean).join(",") || null, driveStopped: data?.timings?.driveStopped ?? null, drivePolls: data?.timings?.drivePolls ?? null, ok: data?.ok ?? null,
      ingress: first?.commandIngress?.tag ?? null, ingressSeq: str(first?.commandIngress?.val?.seq), nextWake: str(first?.nextWake?.tag ?? first?.nextWake), patches: results.reduce((sum, result) => sum + (result?.uiPatches?.length ?? 0), 0),
      events, effects, command: data?.commandPage ? { seq: str(data.commandPage.cursor?.seq), action: named(page)[0] ?? null, window: windowOf(page), bytes: page.length } : null,
      error: data?.error ? deepText(data.error).slice(0, 240) : null,
    };
    const receipt = row.kind === "original-turn-receipt";
    const empty = !row.status && !row.ingress && !row.command && !row.error && !row.events.length && !row.effects.length && (row.kind == null || receipt) && row.requestId == null;
    if (empty || receipt) {
      const key = `${direction} w${worker} ${row.kind ?? "no-kind"}`;
      const held = (trace.collapsed[key] ??= { count: 0, firstAt: row.t, lastAt: row.t, actor: row.actor, data: JSON.stringify(plain(data))?.slice(0, 400), stacks: [], perSecond: {} });
      held.count++;
      held.lastAt = row.t;
      held.perSecond[Math.floor(row.t / 1000)] = (held.perSecond[Math.floor(row.t / 1000)] ?? 0) + 1;
      if (direction === "out" && (held.count === 1 || held.count % 5000 === 0) && held.stacks.length < 6) held.stacks.push(new Error().stack?.split("\n").slice(2, 9).map((line) => line.trim()).join(" < "));
      const run = open_.get(key);
      if (run) { run.count++; run.lastAt = row.t; return; }
      const first = { t: row.t, lastAt: row.t, direction, worker, actor: row.actor, kind: row.kind, collapsed: true, count: 1 };
      open_.set(key, first);
      trace.rows.push(first);
      return;
    }
    open_.clear();
    for (const event of row.events) if (event.kind === "request" && /evaluate|readScene/.test(event.capability ?? "")) {
      drawReqs.add(`${worker} ${event.req}`);
      trace.draw.push({ t: row.t, direction, worker, actor: row.actor, requestId: row.requestId, req: event.req, capability: event.capability, payloads: payloads(data.events) });
    }
    for (const effect of row.effects) if (direction === "in" && drawReqs.has(`${worker} ${effect.req}`)) {
      const all = (Array.isArray(data?.value) ? data.value : [data?.value]).flatMap((result) => result?.effects ?? []).filter((e) => String(e?.val?.req) === effect.req);
      const bytes = payloads(all);
      trace.draw.push({ t: row.t, direction, worker, requestId: row.requestId, req: effect.req, tag: effect.tag, effect: JSON.stringify(plain(all))?.slice(0, 4000), carriesOutput: bytes.some((b) => /outputJson|output/.test(b.text)), payloads: bytes });
    }
    trace.rows.push(row);
    if (trace.rows.length > 120000) trace.shed += trace.rows.splice(0, 20000).length;
  };
  const record = (direction, worker, data) => {
    try { summary(direction, worker, data); } catch (error) { trace.rows.push({ t: at(), direction, worker, failed: String(error).slice(0, 160) }); }
    let body;
    found = new Set();
    try { body = plain(data); } catch { return; }
    const text = JSON.stringify(body) ?? "";
    note(text);
    if (!found.size) return;
    if (trace.messages.length >= 24000) trace.dropped += trace.messages.splice(0, 4000).length;
    trace.messages.push({ t: at(), direction, worker, kind: data?.kind ?? data?.type ?? null, actorId: data?.actorId ?? null, requestId: data?.requestId ?? null, words: [...found], body: text.length > 6000 ? `${text.slice(0, 6000)}…` : text });
  };
  let workers = 0;
  const known = new WeakMap();
  for (const prototype of [Worker.prototype, MessagePort.prototype]) {
    const send = prototype.postMessage;
    prototype.postMessage = function (message, ...rest) {
      if (!known.has(this)) { const id = ++workers; known.set(this, id); this.addEventListener("message", (event) => record("in", id, event.data)); }
      record("out", known.get(this), message);
      return send.call(this, message, ...rest);
    };
  }
  let previous = "";
  setInterval(() => {
    const text = document.body?.innerText ?? "";
    const statuses = [...document.querySelectorAll("[data-status-json]")].map((element) => {
      try {
        const status = JSON.parse(element.getAttribute("data-status-json"));
        return status.progress || status.phase ? { phase: status.phase, computing: status.computing, progress: status.progress, fault: status.fault?.faultCode ?? status.fault?.code } : { nodes: Object.fromEntries(Object.entries(status).map(([id, row]) => [id, row?.status])) };
      } catch { return null; }
    });
    const now = { pill: text.match(/(Computing|Berechn)[^\n]*|[0-9]+ not computed|Sampling edges|Evaluating[^\n]*/)?.[0] ?? null, opening: /Opening example/.test(text), emptyCanvas: /Empty canvas|Leere Zeichenfläche/.test(text), notices: [...new Set(text.match(/[^\n]*(refused|could not|cannot be shown|failed to load|extension failed)[^\n]{0,120}/g) ?? [])].slice(0, 4), statuses };
    const stamp = JSON.stringify(now);
    if (stamp !== previous) { previous = stamp; trace.pill.push({ t: at(), ...now }); }
  }, 250);
};

const session = await open();
const console_ = [];
session.page.on("console", (message) => { const text = message.text(); if (message.type() === "error" || /flowEval|flowTessellate|extension|interactive-job|refus|\[gate\]|scheduled dispatch|toolRun|owner-not-current|requester-retired|stale/.test(text)) console_.push({ t: Date.now(), type: message.type(), text: text.slice(0, 600) }); });
await session.page.addInitScript(probe);
await session.page.addInitScript(why);
const knob = async (page) => {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async (png) => {
    const region = { x0: 92, x1: 142, y0: 410, y1: 540 };
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(0, 0, image.width, image.height).data;
    const lit = (x, y) => { const i = (y * image.width + x) * 4; return data[i] + data[i + 1] + data[i + 2] > 340; };
    for (let y = region.y0; y < region.y1; y++) for (let x = region.x0; x < region.x1 - 7; x++) {
      let solid = true;
      for (let c = x; c < x + 7 && solid; c++) for (let d = y; d < y + 8 && solid; d++) solid = lit(c, d);
      if (solid) return { y: y + 4, x: x + 4 };
    }
    return null;
  }, png);
};
const booted = Date.now();
await session.page.goto(`${base}#/generation${drag ? "2d" : "3d"}`, { timeout: 60000 });
if (example) {
  await session.page.getByRole("combobox").first().waitFor({ timeout: 90000 });
  await session.page.getByRole("combobox").first().click();
  await session.page.locator('[role="option"]', { hasText: example }).first().click({ timeout: 8000 });
}
let dragged = null;
const timing = { firstChangeAfter: null, drawnAfter: null, value: null };
const outline = async (page) => {
  const png = (await page.screenshot()).toString("base64");
  return page.evaluate(async (png) => {
    const image = await createImageBitmap(await (await fetch("data:image/png;base64," + png)).blob());
    const canvas = new OffscreenCanvas(image.width, image.height), context = canvas.getContext("2d");
    context.drawImage(image, 0, 0);
    const data = context.getImageData(800, 140, 630, 620).data;
    let x0 = 630, x1 = -1, y0 = 620, y1 = -1;
    for (let i = 0; i < data.length; i += 4) {
      const [r, g, b] = [data[i], data[i + 1], data[i + 2]];
      if (r + g + b < 62 || (Math.abs(r - 128) < 10 && Math.abs(g - 128) < 10 && Math.abs(b - 128) < 10)) { const x = (i / 4) % 630, y = Math.floor(i / 4 / 630); x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
    }
    return x1 < 0 ? null : { width: x1 - x0 + 1, height: y1 - y0 + 1 };
  }, png);
};
if (drag) {
  let track = null, idle = 0;
  while (Date.now() - booted < 90000 && idle < 4) {
    await session.page.waitForTimeout(1000);
    track = await knob(session.page);
    idle = track && !/Computing|Berechn/.test(await session.page.evaluate(() => document.body.innerText)) ? idle + 1 : 0;
  }
  if (!track) throw new Error("no slider knob found");
  await session.page.screenshot({ path: out.replace(/\.jsonl$/, "-before.png") });
  dragged = await session.page.evaluate(() => window.__pillMark());
  const before = JSON.stringify(await outline(session.page));
  await session.page.mouse.move(track.x, track.y);
  await session.page.mouse.down();
  await session.page.mouse.move(128, track.y, { steps: 5 });
  await session.page.mouse.up();
  const released = Date.now();
  while (Date.now() - released < seconds * 1000) {
    if (timing.drawnAfter === null) {
      const value = await session.page.evaluate(() => Number(((document.body.innerText + [...document.querySelectorAll("[aria-label]")].map((e) => e.getAttribute("aria-label")).join("\n")).match(/Width, slider, value ([0-9.]+)/) ?? [])[1]));
      const shape = await outline(session.page);
      timing.value = value;
      if (timing.firstChangeAfter === null && JSON.stringify(shape) !== before) timing.firstChangeAfter = (Date.now() - released) / 1000;
      if (value !== 30 && shape && shape.height > 4 && Math.abs((shape.width / shape.height) * 11 - 1 - value) <= Math.max(2.5, value * 0.12)) timing.drawnAfter = (Date.now() - released) / 1000;
    }
    await session.page.waitForTimeout(250);
  }
} else await session.page.waitForTimeout(Math.max(0, seconds * 1000 - (Date.now() - booted)));
const trace = await session.page.evaluate(() => window.__pill);
writeFileSync(out.replace(/\.jsonl$/, ".why.json"), await session.page.evaluate(() => JSON.stringify(window.__why, null, 1)));
const ring = await session.page.evaluate(() => (globalThis.__fx ? JSON.stringify(globalThis.__fx.ring) : null));
if (ring) writeFileSync(out.replace(/\.jsonl$/, ".fx.json"), ring);
await session.page.screenshot({ path: out.replace(/\.jsonl$/, ".png") });
const again = { offered: false, pillAfter: null };
if (rest.includes("--again")) {
  const button = session.page.getByText("Evaluate again", { exact: true }).first();
  if (await button.count()) {
    again.offered = true;
    await button.click({ timeout: 8000 });
    await session.page.waitForTimeout(15000);
    again.pillAfter = await session.page.evaluate(() => document.body.innerText.match(/(Computing|[0-9]+ not computed)[^\n]*/)?.[0] ?? null);
    await session.page.screenshot({ path: out.replace(/\.jsonl$/, "-again.png") });
  }
}
await session.context.close();

const count = (test) => trace.messages.filter((m) => test(m.body)).length;
const dispatches = trace.messages.flatMap((m) => ["flowEvalTick", "flowEvalResolve", "flowTessellateResolve", "toolRunStart"].filter((action) => m.body.includes(action)).map((action) => ({
  type: "dispatch", t: m.t, direction: m.direction, worker: m.worker, kind: m.kind, action,
  windowId: m.body.match(/window(?:Id|_id)\W{1,12}([A-Za-z0-9][A-Za-z0-9:_.\-]{2,60})/)?.[1] ?? null,
  delayMs: m.body.match(/delay(?:Ms|_ms)\W{1,6}(\d+)/)?.[1] ?? null,
  refusal: m.body.match(/interactive-job\.[a-z-]+|command-unmeasurable|stale [a-z ]+root|refused[^"\\]{0,80}/)?.[0] ?? null,
})));
const invocations = [];
for (const [index, m] of trace.messages.entries()) {
  for (const found of m.body.matchAll(/"(?:invokeExtension|invoke-extension)"[^{]{0,40}\{[^{}]*?"req":"?(\d+n?)"?[^{}]*?/g)) {
    const req = found[1];
    const around = m.body.slice(found.index, found.index + 500);
    const later = trace.messages.slice(index + 1).filter((o) => new RegExp(`"req":"?${req}"?[,}]`).test(o.body));
    invocations.push({
      type: "invocation", t: m.t, req, extension: around.match(/"extensionId":"([^"]+)"/)?.[1] ?? null, capability: around.match(/"capability":"([^"]+)"/)?.[1] ?? null,
      answers: later.slice(0, 6).map((o) => ({ t: o.t, direction: o.direction, worker: o.worker, kind: o.kind, fault: o.body.match(/extension\.[a-z-]+|retains another[^"\\]{0,60}|"(?:fault|err)"[^,]{0,120}/)?.[0] ?? null })),
      unanswered: later.length === 0,
    });
  }
}
const calls = trace.messages.filter((m) => m.direction === "out" && m.requestId != null && /tessellate|evaluate/.test(m.body) && !/flowEvalTick/.test(m.body)).map((m) => {
  const reply = trace.messages.find((o) => o.direction === "in" && o.worker === m.worker && o.requestId === m.requestId);
  return { type: "worker-call", t: m.t, worker: m.worker, kind: m.kind, actorId: m.actorId, requestId: m.requestId, capability: m.body.match(/tessellateCancel|evaluateCancel|tessellate|evaluate/)?.[0], replyAt: reply?.t ?? null, fault: reply?.body.match(/extension\.[a-z-]+|retains another[^"\\]{0,60}|interactive-job\.[a-z-]+/)?.[0] ?? null };
});
const last = trace.pill.at(-1) ?? null;
const preview = [...trace.pill].reverse().flatMap((p) => p.statuses).find((s) => s?.progress) ?? null;
const unanswered = invocations.filter((i) => i.unanswered);
const computing = Boolean(last?.pill);
const owes = !computing ? "nothing: the pill has ended"
  : unanswered.length ? `a reply that never came: ${unanswered.map((i) => `${i.extension}.${i.capability}#${i.req}`).join(", ")}`
  : (preview?.progress?.inFlight ?? 0) > 0 ? `inFlight=${preview.progress.inFlight} although every invocation seen was answered: a reply was not settled (see the fault of its answer)`
  : invocations.length === 0 ? "inFlight=0, so no reply is counted: a tick is owed or armed and never runs (no invocation effect was recognised: read the worker-call rows and the messages file)"
  : "no reply: a tick that is owed or armed and never runs (see the last dispatches per window)";
const verdict = { type: "verdict", seconds, owes, lastPill: last?.pill, openingNotice: last?.opening, lastPreviewStatus: preview, messages: trace.messages.length, dropped: trace.dropped, ticks: count((b) => b.includes("flowEvalTick")), resolves: count((b) => b.includes("flowEvalResolve")), tessellateResolves: count((b) => b.includes("flowTessellateResolve")), invocations: invocations.length, workerCalls: calls.length, faultedCalls: calls.filter((c) => c.fault).length };
const rows = trace.rows.filter((row) => row.t >= (dragged ?? 0));
const dispatched = rows.flatMap((row, index) => row.direction === "in" ? (row.effects ?? []).filter((e) => e.action).map((e) => ({ t: row.t, index, worker: row.worker, action: e.action, window: e.window, delayMs: e.delayMs })) : []);
const commands = rows.map((row, index) => ({ ...row, index })).filter((row) => row.direction === "out" && row.command?.action);
const taken = new Set();
const neverSent = dispatched.filter((d) => { const match = commands.find((c) => !taken.has(c.index) && c.index > d.index - 3 && c.command.action === d.action && (d.window == null || c.command.window === d.window)); if (match) taken.add(match.index); return !match; });
const extensionCalls = rows.flatMap((row, index) => row.direction === "out" ? (row.events ?? []).filter((e) => e.kind === "request").map((e) => {
  let answer = null;
  for (const other of rows.slice(index + 1)) { if (other.worker === row.worker && other.direction === "in" && (other.effects ?? []).some((f) => f.req === e.req && /respond/i.test(f.tag ?? ""))) { answer = other; break; } }
  return { t: row.t, worker: row.worker, actor: row.actor, req: e.req, capability: e.capability, answeredAt: answer?.t ?? null, says: answer?.effects.find((f) => f.req === e.req)?.says ?? null };
}) : []);
const rejections = rows.flatMap((row) => (row.effects ?? []).filter((e) => /rejected|refused|busy|stale|faulted/i.test(e.says ?? "")).map((e) => ({ t: row.t, says: e.says, names: e.names })));
Object.assign(verdict, { again, ...timing, drawMessages: trace.draw.length, flood: Object.fromEntries(Object.entries(trace.collapsed).map(([key, held]) => [key, held.count])), shedRows: trace.shed, draggedAt: dragged, drewAfterDrag: drag ? !last?.emptyCanvas && !last?.pill : null, emptyCanvas: last?.emptyCanvas, rows: rows.length, neverSent: neverSent.map(({ index, ...d }) => d), extensionCalls, unanswered: extensionCalls.filter((c) => c.answeredAt == null).length, rejections: rejections.slice(0, 40), gate: console_.filter((c) => c.text.includes("[gate]")).map((c) => c.text).slice(-20), lastRows: rows.slice(-12) });
verdict.owes = !computing ? "nothing: the pill has ended" : "read neverSent, extensionCalls, rejections and lastRows";
writeFileSync(out.replace(/\.jsonl$/, ".draw.jsonl"), trace.draw.map((row) => JSON.stringify(row)).join("\n") + "\n");
writeFileSync(out.replace(/\.jsonl$/, ".flood.json"), JSON.stringify(trace.collapsed, null, 1));
writeFileSync(out.replace(/\.jsonl$/, ".rows.jsonl"), trace.rows.map((row) => JSON.stringify(row)).join("\n") + "\n");
writeFileSync(out, [verdict, ...trace.pill.map((p) => ({ type: "pill", ...p })), ...dispatches, ...invocations, ...calls, ...console_.map((c) => ({ type: "console", ...c, t: c.t - booted }))].map((row) => JSON.stringify(row)).join("\n") + "\n");
writeFileSync(out.replace(/\.jsonl$/, ".messages.jsonl"), trace.messages.map((m) => JSON.stringify(m)).join("\n") + "\n");
console.log(JSON.stringify(verdict));
