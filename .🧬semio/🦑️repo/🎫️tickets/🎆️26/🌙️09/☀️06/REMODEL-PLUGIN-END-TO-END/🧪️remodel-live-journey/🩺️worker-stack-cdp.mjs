/** 🧭️ Captures worker panic stacks through CDP without changing worker code. */
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const option = (name, fallback) => process.argv.includes(`--${name}`) ? process.argv[process.argv.indexOf(`--${name}`) + 1] : fallback;
const out = resolve(option("out", join(dirname(fileURLToPath(import.meta.url)), "..", "🗑️generated", "worker-stack")));
mkdirSync(out, { recursive: true });
const records = [], scripts = new Map(), sessions = new Map();
const output = () => writeFileSync(join(out, "worker-stack.json"), JSON.stringify({ records, scripts: [...scripts.values()] }, null, 2));
const record = value => { if (records.length < 512) records.push({ at: new Date().toISOString(), ...value }); output(); };

/** 📬️ Nested CDP sessions over one page's non-flattened Target transport. */
function connection(root) {
  let next = 0;
  const pending = new Map();
  const send = async (session, method, params = {}) => {
    if (!session) return root.send(method, params);
    const id = ++next;
    const result = new Promise((resolve, reject) => pending.set(id, { resolve, reject }));
    try { await send(session.parent, "Target.sendMessageToTarget", { sessionId: session.id, message: JSON.stringify({ id, method, params }) }); }
    catch (error) { pending.delete(id); throw error; }
    return result;
  };
  const attached = async (parent, event) => {
    const { sessionId: id, targetInfo } = event;
    const session = { id, parent, target: targetInfo };
    sessions.set(id, session);
    const worker = targetInfo.type === "worker";
    if (worker) record({ kind: "worker-attached", target: targetInfo });
    try {
      await send(session, "Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: false });
    } catch (error) { if (!worker) record({ kind: "auto-attach-refused", target: targetInfo, error: String(error) }); }
    if (worker) {
      for (const [method, params] of [["Runtime.enable", {}], ["Debugger.enable", {}], ["Debugger.setAsyncCallStackDepth", { maxDepth: 32 }], ["Debugger.setPauseOnExceptions", { state: "uncaught" }]]) {
        try { await send(session, method, params); } catch (error) { record({ kind: "enable-refused", target: targetInfo, method, error: String(error) }); }
      }
    }
    try { await send(session, "Runtime.runIfWaitingForDebugger"); } catch (error) { record({ kind: "resume-refused", target: targetInfo, error: String(error) }); }
  };
  const event = (session, method, params) => {
    if (method === "Target.attachedToTarget") { void attached(session, params); return; }
    if (method === "Target.detachedFromTarget") { sessions.delete(params.sessionId); return; }
    if (method === "Target.receivedMessageFromTarget") {
      const child = sessions.get(params.sessionId);
      if (!child) { record({ kind: "unmapped-session", id: params.sessionId }); return; }
      const message = JSON.parse(params.message);
      if (message.id !== undefined) {
        const waiter = pending.get(message.id);
        if (waiter) { pending.delete(message.id); message.error ? waiter.reject(new Error(message.error.message)) : waiter.resolve(message.result); }
      } else if (message.method) event(child, message.method, message.params ?? {});
      return;
    }
    if (session?.target.type !== "worker") return;
    if (method === "Debugger.scriptParsed" && (params.scriptLanguage === "WebAssembly" || String(params.url).startsWith("wasm:"))) {
      if (scripts.size < 512) scripts.set(`${session.id}:${params.scriptId}`, { sessionId: session.id, scriptId: params.scriptId, url: params.url, hash: params.hash });
    } else if (method === "Runtime.consoleAPICalled") {
      const text = (params.args ?? []).map(arg => arg.value ?? arg.description ?? "").join(" ");
      if (/panic|panicked|catalog owner remains retained/i.test(text)) record({ kind: "console", target: session.target, type: params.type, text, stackTrace: params.stackTrace ?? null });
    } else if (method === "Runtime.exceptionThrown") {
      record({ kind: "exception", target: session.target, details: params.exceptionDetails });
    } else if (method === "Debugger.paused") {
      record({ kind: "paused", target: session.target, reason: params.reason, data: params.data, callFrames: params.callFrames, asyncStackTrace: params.asyncStackTrace ?? null });
      void send(session, "Debugger.resume").catch(error => record({ kind: "debugger-resume-refused", error: String(error) }));
    }
  };
  root.on("Target.attachedToTarget", params => event(null, "Target.attachedToTarget", params));
  root.on("Target.detachedFromTarget", params => event(null, "Target.detachedFromTarget", params));
  root.on("Target.receivedMessageFromTarget", params => event(null, "Target.receivedMessageFromTarget", params));
  return { start: () => root.send("Target.setAutoAttach", { autoAttach: true, waitForDebuggerOnStart: true, flatten: false }) };
}

const { chromium } = createRequire(`${process.env.SEMIO_PLAYGROUND_COPY ?? process.env.HOME + "/.rb/pg"}/package.json`)("@playwright/test");
const launch = chromium.launch.bind(chromium);
chromium.launch = async (...args) => {
  const browser = await launch(...args);
  const newContext = browser.newContext.bind(browser);
  browser.newContext = async (...options) => {
    const context = await newContext(...options);
    const newPage = context.newPage.bind(context);
    context.newPage = async (...pageOptions) => {
      const page = await newPage(...pageOptions);
      const cdp = await context.newCDPSession(page);
      await connection(cdp).start();
      return page;
    };
    return context;
  };
  return browser;
};
try {
  if (process.argv.includes("--self-test")) {
    const browser = await chromium.launch({ channel: "chrome" });
    try {
      const context = await browser.newContext();
      const page = await context.newPage();
      await page.goto("about:blank");
      await page.evaluate(() => {
        const code = `const bytes = [0,97,115,109,1,0,0,0,1,4,1,96,0,0,2,13,1,3,101,110,118,5,112,97,110,105,99,0,0,3,2,1,0,7,8,1,4,98,111,111,109,0,1,10,6,1,4,0,16,0,11]; WebAssembly.instantiate(Uint8Array.from(bytes), {env:{panic:()=>console.error('[semio-plugin panic] synthetic')}}).then(({instance})=>instance.exports.boom());`;
        window.__workerStackDiagnostic = new Worker(URL.createObjectURL(new Blob([code], { type: "text/javascript" })));
      });
      const until = Date.now() + 15_000;
      while (!records.some(row => row.kind === "console" && row.text.includes("synthetic")) && Date.now() < until) await page.waitForTimeout(100);
      const event = records.find(row => row.kind === "console" && row.text.includes("synthetic"));
      const frames = event?.stackTrace?.callFrames ?? [];
      const wasm = frames.some(frame => String(frame.url).startsWith("wasm:") || scripts.has(`${[...sessions.values()].find(session => session.target.targetId === event.target.targetId)?.id}:${frame.scriptId}`));
      if (!event || !wasm) throw Error(`synthetic worker panic lacked a WebAssembly frame: ${JSON.stringify(event ?? null)}`);
      record({ kind: "self-test-passed", wasmFrames: frames.filter(frame => String(frame.url).startsWith("wasm:")).length });
    } finally { await browser.close(); }
  } else {
    const { runJourney } = await import("./📜️journey.mjs");
    const report = await runJourney(["shell-reopen-photos"]);
    record({ kind: "journey-finished", passed: report.passed });
    process.exitCode = report.passed ? 0 : 1;
  }
} catch (error) {
  record({ kind: "diagnostic-failed", error: String(error?.stack ?? error) });
  process.exitCode = 1;
} finally { output(); }
