/** 🦊 Verifies detail SVG parity in installed Firefox over WebDriver BiDi. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, mkdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const [baseline, candidate, executable, style = "realistic"] = process.argv.slice(2);
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const profile = await mkdtemp(join(generated, "fx-"));
await writeFile(join(profile, "user.js"), 'user_pref("ui.prefersReducedMotion", 1);\nuser_pref("intl.accept_languages", "en-US");\n');
const firefox = spawn(executable ?? "/Applications/Firefox.app/Contents/MacOS/firefox", ["-headless", "-no-remote", "-profile", profile, "--remote-debugging-port", "0"], { stdio: ["ignore", "ignore", "pipe"] });
let socket;
try {
  const endpoint = await new Promise((resolve, reject) => {
    let output = "";
    const timer = setTimeout(() => reject(new Error(output || "Firefox did not announce WebDriver BiDi")), 20_000);
    firefox.on("error", (error) => { clearTimeout(timer); reject(error); });
    firefox.on("exit", () => { clearTimeout(timer); reject(new Error(output)); });
    firefox.stderr.on("data", (chunk) => {
      output += chunk;
      const url = /WebDriver BiDi listening on (ws:\/\/[^\s]+)/u.exec(output)?.[1];
      if (url !== undefined) { clearTimeout(timer); resolve(url); }
    });
  });
  socket = new WebSocket(`${endpoint}/session`);
  await Promise.race([once(socket, "open"), once(socket, "error").then(([event]) => { throw event.error; })]);
  const requests = new Map();
  const errors = [];
  let id = 0;
  socket.addEventListener("message", ({ data }) => {
    const reply = JSON.parse(data);
    if (reply.method === "log.entryAdded" && reply.params.type === "javascript" && reply.params.level === "error") errors.push(reply.params.text);
    requests.get(reply.id)?.(reply);
  });
  const send = (method, params) => new Promise((resolve, reject) => {
    const request = ++id;
    const timer = setTimeout(() => {
      requests.delete(request);
      reject(new Error(`Timed out: ${method}`));
    }, 60_000);
    requests.set(request, (reply) => {
      clearTimeout(timer);
      requests.delete(request);
      if (reply.type === "error") reject(new Error(`${method}: ${reply.message}`));
      else resolve(reply.result);
    });
    socket.send(JSON.stringify({ id: request, method, params }));
  });
  await send("session.new", { capabilities: {} });
  await send("session.subscribe", { events: ["log.entryAdded"] });
  const route = style === "realistic" ? "/#/humans/person-pushing-bicycle" : "/#/components/reclaimed-cast-iron-bathtub";
  const poses = style === "realistic" ? ["walk-heel-strike-l", "parking-raises-wheel"] : ["reinstalled", "filled"];
  const ink = '[data-viewer] [data-stage] [data-staffage-figure][data-fit="paper"] svg';
  const card = `[data-card="${poses[1]}"]`;
  const address = (origin, pose, selected) => `${origin}${route}?${new URLSearchParams({ vp: "front", st: selected, scale: "50", pose, view: "dark-line" })}`;
  const evaluate = async (context, expression) => {
    const result = await send("script.evaluate", { expression, target: { context }, awaitPromise: true });
    assert.equal(result.type, "success", JSON.stringify(result.exceptionDetails));
    return result.result.value;
  };
  const waitFor = (expression) => `(async () => {
    const end = performance.now() + 45000;
    while (performance.now() < end) {
      const value = ${expression};
      if (value) return value;
      await new Promise(resolve => setTimeout(resolve, 50));
    }
    throw new Error("Timed out waiting for the drawing");
  })()`;
  const markup = `document.querySelector(${JSON.stringify(ink)})?.outerHTML`;
  const open = async (origin, pose, selected = style) => {
    const { context } = await send("browsingContext.create", { type: "tab" });
    await send("browsingContext.setViewport", { context, viewport: { width: 1280, height: 800 } });
    await send("browsingContext.navigate", { context, url: address(origin, pose, selected), wait: "complete" });
    const settled = `!document.querySelector('[data-stage][aria-busy="true"]') && !/Loading the .* rendition/i.test(document.querySelector('[data-viewer]')?.innerText ?? '')`;
    return { context, svg: await evaluate(context, waitFor(`(${settled}) && ${markup}`)) };
  };
  const reference = await open(baseline, poses[1]);
  if (style !== "realistic") assert.notEqual(reference.svg, (await open(baseline, poses[1], "realistic")).svg);
  const page = await open(candidate, poses[0]);
  assert.notEqual(page.svg, reference.svg);
  await evaluate(page.context, `document.querySelector(${JSON.stringify(card)}).click()`);
  assert.equal(await evaluate(page.context, waitFor(`${markup} === ${JSON.stringify(reference.svg)}`)), true);
  assert.equal(await evaluate(page.context, `document.querySelector(${JSON.stringify(card)}).getAttribute("aria-checked")`), "true");
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ engine: "installed Firefox", style, exactSvg: true, clickedPose: poses[1], uncaughtExceptions: errors.length }));
} finally {
  socket?.close();
  if (firefox.exitCode === null && firefox.signalCode === null && firefox.pid !== undefined) {
    firefox.kill();
    await once(firefox, "exit");
  }
  await rm(profile, { recursive: true, force: true });
}
