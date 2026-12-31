/** 🐺 Verifies the two shipped editors in the installed Firefox through WebDriver BiDi. */
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as wait } from "node:timers/promises";

const [executable, folder, out, pagePort = "7332", driverPort = "9228"] = process.argv.slice(2);
if (!executable || !folder || !out) throw new Error("Usage: native-firefox.mjs <firefox executable> <site folder> <output folder> [<page port>] [<driver port>]");
mkdirSync(out, { recursive: true });
const here = dirname(fileURLToPath(import.meta.url));
const root = mkdtempSync(join(resolve(out), "firefox-native-"));
const profile = join(root, "profile");
const home = join(root, "home");
const unavailable = join(root, "unavailable");
mkdirSync(profile);
mkdirSync(home);
const server = spawn("repo", ["tools", "exec", "--light", "python", "--", "-I", join(here, "serve.py"), folder, pagePort, unavailable], { stdio: "ignore" });
const browser = spawn(executable, ["-headless", "-no-remote", "-profile", profile, "--remote-debugging-port", driverPort], {
  env: { ...process.env, ...(process.platform === "darwin" ? { CFFIXED_USER_HOME: home } : {}) },
  stdio: "ignore",
});
const pending = new Map();
let socket, latest = 0;
async function until(label, attempt, milliseconds) {
  const end = Date.now() + milliseconds;
  while (Date.now() < end) {
    const value = await attempt();
    if (value) return value;
    await wait(450);
  }
  throw new Error(`Timed out waiting for ${label}`);
}
function connect() {
  const socket = new WebSocket(`ws://127.0.0.1:${driverPort}/session`);
  return new Promise((resolve) => {
    socket.addEventListener("open", () => resolve(socket), { once: true });
    socket.addEventListener("error", () => resolve(undefined), { once: true });
  });
}
function request(method, params = {}) {
  const id = ++latest;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(new Error(`${method} timed out`));
    }, 35000);
    pending.set(id, (message) => {
      clearTimeout(timer);
      if (message.type === "success") resolve(message.result);
      else reject(new Error(`${method}: ${message.message}`));
    });
    socket.send(JSON.stringify({ id, method, params }));
  });
}
try {
  socket = await until("Firefox BiDi listener", connect, 20000);
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    pending.get(message.id)?.(message);
    pending.delete(message.id);
  });
  const session = await request("session.new", { capabilities: {} });
  console.log("Firefox", session.capabilities.browserVersion);
  const { contexts: [{ context }] } = await request("browsingContext.getTree");
  const evaluate = async (expression) => {
    const result = await request("script.evaluate", { expression, target: { context }, awaitPromise: true });
    if (result.type === "exception") throw new Error(result.exceptionDetails.text);
    return result.result.value;
  };
  const editorReady = 'document.body.innerText.includes("semio · gis ·") && document.body.innerText.includes("Inspection") && !document.body.innerText.includes("The editor stopped")';
  const saved = () => evaluate(`Array.from(document.querySelectorAll("[role=status]")).some(node => node.textContent.trim().replace(/[.]$/, "") === "Saved in this browser")`);
  const library = async (label, count, previousChanged) => {
    await until(`${label} File menu`, () => evaluate(`(() => { const button = Array.from(document.querySelectorAll("[role=menubar] [role=menuitem]")).find(node => node.textContent.trim() === "File"); if (!button) return false; button.click(); return true; })()`), 10000);
    await until(`${label} Documents menu`, () => evaluate(`(() => { const button = Array.from(document.querySelectorAll("[role=menuitem]")).find(node => node.textContent.trim().startsWith("Documents in this browser")); if (!button) return false; button.click(); return true; })()`), 10000);
    const encoded = await until(`${label} library rows`, () => evaluate(`(() => { const library = document.querySelector("[data-semio-document-library]"); if (!library) return false; const rows = Array.from(library.querySelectorAll("[data-semio-document-id]")); const current = rows.filter(row => row.querySelector("button[aria-current=true]")); const changed = current[0]?.querySelector("time")?.getAttribute("datetime"); return rows.length === ${count} && current.length === 1 && changed && (${JSON.stringify(previousChanged ?? null)} === null || changed !== ${JSON.stringify(previousChanged ?? null)}) ? JSON.stringify({ ids: rows.map(row => row.getAttribute("data-semio-document-id")).sort(), current: current[0].getAttribute("data-semio-document-id"), changed }) : false; })()`), 20000);
    await until(`${label} library close`, () => evaluate(`(() => { const library = document.querySelector("[data-semio-document-library]"); const button = library && Array.from(library.querySelectorAll("button")).find(node => node.textContent.trim() === "Back to the document"); if (!button) return false; button.click(); return true; })()`), 10000);
    await until(`${label} library closed`, () => evaluate(`!document.querySelector("[data-semio-document-library]")`), 10000);
    return JSON.parse(encoded);
  };
  for (const [route, fixture, count] of [["map", "drop.js", 1], ["terrain", "asc.js", 2]]) {
    await request("browsingContext.navigate", { context, url: `http://localhost:${pagePort}/${route}/`, wait: "interactive" });
    await until(`${route} editor`, () => evaluate(editorReady), 45000);
    await until(`${route} canvas`, () => evaluate('Array.from(document.querySelectorAll("canvas")).some((canvas) => canvas.clientWidth > 200 && canvas.clientHeight > 200)'), 15000);
    const before = await library(`${route} before import`, count);
    await evaluate(`(() => { const state = window.__firefoxSave = { saving: false, saved: false }; new MutationObserver((_changes, observer) => { const notices = Array.from(document.querySelectorAll("[role=status]"), node => node.textContent.trim()); if (notices.some(text => ["Saving in this browser", "Saving in this browser…", "Saving in this browser..."].includes(text))) state.saving = true; if (state.saving && notices.some(text => text.replace(/[.]$/, "") === "Saved in this browser")) { state.saved = true; observer.disconnect(); } }).observe(document.body, { subtree: true, childList: true, characterData: true }); })()`);
    await evaluate(readFileSync(join(here, "page", fixture), "utf8"));
    const after = await library(`${route} after import`, count, before.changed);
    if (JSON.stringify(after.ids) !== JSON.stringify(before.ids) || after.current !== before.current) throw new Error(`${route} import changed document identity or count`);
    await until(`${route} import saved`, saved, 45000);
    await until(`${route} offline cache`, () => evaluate(`(async () => {
      const keys = (await (await caches.open("semio-gis-offline")).keys()).map((request) => decodeURIComponent(request.url));
      return !!navigator.serviceWorker.controller && keys.some((url) => url.endsWith("/🌍️gis/🔣️.json")) && keys.some((url) => url.includes(".core.wasm.gz.bin")) && keys.some((url) => url.endsWith("/${route}/"));
    })()`), 20000);
    writeFileSync(unavailable, "disconnect");
    const reachable = await fetch(`http://localhost:${pagePort}/${route}/`, { signal: AbortSignal.timeout(3000) }).then(() => true, () => false);
    if (reachable) throw new Error("Pages origin remained reachable");
    try {
      await request("browsingContext.reload", { context, wait: "interactive" });
      await until(`${route} editor offline`, () => evaluate(editorReady), 45000);
      await until(`${route} saved document offline`, saved, 45000);
      const reopened = await library(`${route} offline`, count);
      if (JSON.stringify(reopened) !== JSON.stringify(after)) throw new Error(`${route} offline reopen changed document identity, count or revision`);
      const { data } = await request("browsingContext.captureScreenshot", { context, format: { type: "image/jpeg", quality: 0.6 } });
      writeFileSync(join(out, `firefox-native-${route}.jpg`), Buffer.from(data, "base64"));
      console.log(route, "reopened after origin disconnected");
    } finally {
      rmSync(unavailable, { force: true });
    }
  }
} finally {
  socket?.close();
  browser.kill();
  server.kill();
}
