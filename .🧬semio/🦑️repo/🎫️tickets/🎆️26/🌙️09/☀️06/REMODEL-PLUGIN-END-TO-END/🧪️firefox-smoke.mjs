/** 🧭 Checks the static Remodel boot from an installed Firefox via its WebDriver BiDi endpoint. */
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { isAbsolute, join } from "node:path";
import { verifyAuthoredCoreRouteInPageV1 } from "./🧪️remodel-live-journey/📜️authored-core-route.mjs";
import { setTimeout as delay } from "node:timers/promises";

const [executable, origin, output, port = "0", auditPath] = process.argv.slice(2);
if (auditPath && !isAbsolute(auditPath)) throw Error("The authored-site audit path must be absolute");
let audit, checkAuthoredSitePinsV1;
if (auditPath) {
  const pins = await import("./🧪️remodel-live-journey/📜️authored-site-pins.mjs");
  audit = pins.readAuthoredSiteAuditV1(auditPath, process.env.SEMIO_REMODEL_EXPECTED_CORE_SHA256);
  checkAuthoredSitePinsV1 = pins.checkAuthoredSitePinsV1;
  await checkAuthoredSitePinsV1(origin, audit);
}
const examples = audit || process.env.SEMIO_FIREFOX_CANONICAL_EXAMPLES === "1"
  ? JSON.parse(await readFile(new URL("./🧪️canonical-examples.json", import.meta.url), "utf8"))
  : undefined;
await mkdir(output, { recursive: true });
const profile = await mkdtemp(join(output, "profile-"));
const browser = spawn(executable, ["-headless", "-no-remote", "-profile", profile,
  "--remote-debugging-port", port, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
const closed = new Promise(resolve => browser.once("close", resolve));
let spawnError;
browser.once("error", error => { spawnError = error; });
const report = { engine: "Firefox", origin, events: [], passed: false };
let socket, commandId = 0;
const pending = new Map();
try {
  const started = Date.now();
  let diagnostics = "";
  browser.stderr.on("data", data => { diagnostics = (diagnostics + data).slice(-4096); });
  let endpoint;
  while (!(endpoint = /WebDriver BiDi listening on (ws:\/\/127\.0\.0\.1:[1-9]\d*)/u.exec(diagnostics)?.[1])) {
    if (spawnError) throw spawnError;
    if (browser.exitCode !== null || Date.now() - started > 15000) throw new Error(diagnostics);
    await delay(100);
  }
  socket = new WebSocket(`${endpoint}/session`);
  const connection = new AbortController();
  try {
    await Promise.race([once(socket, "open", { signal: connection.signal }), delay(10000, undefined, { signal: connection.signal }).then(() => { throw new Error("Firefox BiDi connection timed out"); })]);
  } finally {
    connection.abort();
  }
  socket.addEventListener("message", ({ data }) => {
    const response = JSON.parse(data);
    if (response.type === "event") {
      report.events.push(response.params);
      return;
    }
    const wait = pending.get(response.id);
    if (!wait) return;
    clearTimeout(wait.timer);
    pending.delete(response.id);
    if (response.type === "success") wait.resolve(response.result);
    else wait.reject(new Error(response.message));
  });
  const invoke = (method, params = {}) => new Promise((resolve, reject) => {
    const id = ++commandId;
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error(`Firefox BiDi ${method} timed out`));
    }, 35000);
    pending.set(id, { resolve, reject, timer });
    socket.send(JSON.stringify({ id, method, params }));
  });
  const { capabilities } = await invoke("session.new", { capabilities: {} });
  report.version = capabilities.browserVersion;
  await invoke("session.subscribe", { events: ["log.entryAdded"] });
  const { contexts } = await invoke("browsingContext.getTree", { maxDepth: 0 });
  const { context } = contexts[0];
  if (examples) await invoke("browsingContext.setViewport", { context, viewport: { width: 1440, height: 900 } });
  await invoke("browsingContext.navigate", { context, url: origin, wait: "interactive" });
  const deadline = Date.now() + 30000;
  while (Date.now() < deadline) {
    const { result } = await invoke("script.evaluate", { target: { context }, awaitPromise: false,
      expression: 'JSON.stringify({ ready: Boolean(document.querySelector("[data-semio-os-ready]")), title: document.title, text: document.body.innerText.slice(0, 1000) })' });
    report.page = JSON.parse(result.value);
    if (report.page.ready) break;
    await delay(250);
  }
  let browserRoute;
  if (audit && report.page?.ready) {
    const core = audit.core;
    const expected = { url: new URL("/" + core.path.split("/").map(encodeURIComponent).join("/"), origin).href, split: core.format === "split-gzip", gzip: true, bytes: core.bytes, sha256: core.sha256 };
    const expression = `(async () => JSON.stringify(await (${verifyAuthoredCoreRouteInPageV1.toString()})(${JSON.stringify(expected)})))()`;
    const answer = await invoke("script.evaluate", { target: { context }, awaitPromise: true, expression });
    if (answer.type !== "success") throw new Error(`Firefox core route failed: ${answer.exceptionDetails?.text}`);
    browserRoute = JSON.parse(answer.result.value);
  }
  if (examples && report.page?.ready) {
    const evaluate = async expression => {
      const answer = await invoke("script.evaluate", { target: { context }, awaitPromise: false, expression });
      if (answer.type !== "success") throw new Error(`Firefox evaluation failed: ${answer.exceptionDetails?.text}`);
      return JSON.parse(answer.result.value);
    };
    await evaluate(`(() => {
      const close = [...document.querySelectorAll("[data-semio-sample-offer] button")].find(button => button.textContent.trim() === "Close");
      close?.click();
      return "true";
    })()`);
    const placement = await evaluate(`(() => {
      const picker = document.getElementById(${JSON.stringify(examples.controlId)});
      if (!picker || picker.getAttribute("role") !== "combobox") return "null";
      picker.focus();
      const bounds = picker.getBoundingClientRect();
      const target = document.elementFromPoint(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
      return JSON.stringify({ left: bounds.left, right: bounds.right, width: innerWidth, focused: picker === document.activeElement,
        visible: target !== null && picker.contains(target), sequence: Number(picker.getAttribute("data-commit-sequence")) });
    })()`);
    if (!placement?.focused || !placement.visible || placement.left < 0 || placement.right > placement.width) {
      throw new Error("Firefox Examples control is outside the visible tab order or covered");
    }
    const openExamples = () => invoke("input.performActions", { context, actions: [{ type: "key", id: "example-keys", actions: [
      { type: "keyDown", value: "\uE007" }, { type: "keyUp", value: "\uE007" },
    ] }] });
    await openExamples();
    const options = await evaluate(`JSON.stringify([...document.querySelectorAll('[role="option"]')].map(option => option.getAttribute("aria-label") ?? option.textContent.trim()))`);
    for (const entry of examples.examples) if (!options.includes(entry.en)) throw new Error(`Firefox did not open the ${entry.en} example option`);
    const selectExample = async (name, after) => {
      const offered = await evaluate(`(() => {
        const option = [...document.querySelectorAll('[role="option"]')].find(item => (item.getAttribute("aria-label") ?? item.textContent.trim()) === ${JSON.stringify(name)});
        option?.click();
        return JSON.stringify(Boolean(option));
      })()`);
      if (!offered) throw new Error(`Firefox did not offer ${name}`);
      const until = Date.now() + 30000;
      do {
        const active = await evaluate(`(() => {
          const text = document.body.innerText;
          const ready = document.querySelector('[data-semio-os-ready]') && !text.includes("Opening example ") && !text.includes("could not be opened");
          const trigger = document.getElementById(${JSON.stringify(examples.controlId)});
          return JSON.stringify(ready && trigger ? { name: trigger.textContent.trim(), sequence: Number(trigger.dataset.commitSequence) } : null);
        })()`);
        if (active?.name === name && active.sequence > after) return active;
        await delay(250);
      } while (Date.now() < until);
      throw new Error(`Firefox did not open ${name}`);
    };
    const selected = await selectExample(examples.examples[1].en, placement.sequence);
    await evaluate(`(document.getElementById(${JSON.stringify(examples.controlId)})?.focus(), "true")`);
    await openExamples();
    const empty = await selectExample(examples.empty.en, selected.sequence);
    report.examples = { placement, options, selected, empty };
  }
  const { data } = await invoke("browsingContext.captureScreenshot", { context, origin: "viewport" });
  await writeFile(join(output, "firefox.png"), Buffer.from(data, "base64"));
  await invoke("session.end");
  if (!report.page?.ready) throw new Error("Remodel did not reach ready state");
  if (report.events.some(event => event.level === "error")) throw new Error("Firefox reported console errors");
  if (audit) {
    if (!report.examples || !browserRoute) throw new Error("Firefox authored Examples evidence is incomplete");
    await checkAuthoredSitePinsV1(origin, audit);
    report.browser = "firefox";
    report.url = origin;
    report.core = { candidateReceiptSha256: audit.candidateReceiptSha256, runtimeManifestSha256: audit.runtimeManifestSha256, sha256: audit.core.sha256, browserRoute };
    report.steps = [{ id: "shell-canonical-examples", status: "passed" }];
  }
  report.passed = true;
} catch (error) {
  report.error = String(error);
  process.exitCode = 1;
} finally {
  socket?.close();
  if (browser.exitCode === null) browser.kill();
  await closed;
  await rm(profile, { recursive: true, force: true });
  await writeFile(join(output, "report.json"), JSON.stringify(report, null, 2));
  console.log(`Firefox smoke ${report.passed ? "passed" : report.error}`);
}
