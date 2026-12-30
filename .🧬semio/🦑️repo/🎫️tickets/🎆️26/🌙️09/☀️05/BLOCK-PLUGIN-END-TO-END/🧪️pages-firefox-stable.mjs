import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { setTimeout as sleep } from "node:timers/promises";
import edit from "./🔣️block2d-edit-history.json" with { type: "json" };

const [origin, firefox, profile] = process.argv.slice(2);
assert.equal(new URL(origin).hostname, "127.0.0.1");
const browser = spawn(firefox, ["--headless", "--no-remote", "--profile", profile, "--remote-debugging-port", "0"], {
  stdio: ["ignore", "ignore", "pipe"],
});
const closed = once(browser, "close");
let startup = "";
const ready = Promise.withResolvers();
browser.stderr.setEncoding("utf8").on("data", (chunk) => {
  startup = (startup + chunk).slice(-4096);
  const match = /WebDriver BiDi listening on (ws:\/\/127\.0\.0\.1:\d+)/u.exec(startup);
  if (match) ready.resolve(new URL("/session", match[1]).href);
});
let socket;
try {
  const endpoint = await Promise.race([
    ready.promise,
    closed.then(([code]) => { throw new Error(`Firefox exited with ${code}: ${startup}`); }),
    sleep(12000, undefined, { ref: false }).then(() => { throw new Error(`Firefox BiDi unavailable: ${startup}`); }),
  ]);
  socket = new WebSocket(endpoint);
  await Promise.race([
    new Promise((resolve, reject) => {
      socket.addEventListener("open", resolve, { once: true });
      socket.addEventListener("error", reject, { once: true });
    }),
    sleep(10000, undefined, { ref: false }).then(() => { throw new Error("Firefox BiDi could not connect"); }),
  ]);
  let sequence = 0;
  async function send(method, params) {
    const id = ++sequence;
    const pending = Promise.withResolvers();
    const receive = (message) => {
      const reply = JSON.parse(message.data);
      if (reply.id === id) pending.resolve(reply);
    };
    socket.addEventListener("message", receive);
    try {
      socket.send(JSON.stringify({ id, method, params }));
      const reply = await Promise.race([
        pending.promise,
        sleep(12000, undefined, { ref: false }).then(() => { throw new Error(`${method} timed out`); }),
      ]);
      assert.equal(reply.type, "success", JSON.stringify(reply));
      return reply.result;
    } finally {
      socket.removeEventListener("message", receive);
    }
  }

  async function evaluate(context, expression) {
    const response = await send("script.evaluate", { expression, target: { context }, awaitPromise: false });
    assert.equal(response.type, "success", JSON.stringify(response));
    return response.result.value;
  }

  async function waitFor(context, expression, description) {
    const until = Date.now() + 12000;
    do {
      const observed = await evaluate(context, expression);
      if (observed) return observed;
      await sleep(100);
    } while (Date.now() < until);
    throw new Error(description);
  }

  async function click(context, selector, description) {
    const center = await waitFor(context, `(() => {
      const bounds = document.querySelector(${JSON.stringify(selector)})?.getBoundingClientRect();
      if (!bounds?.width || !bounds.height) return false;
      const x = Math.round(bounds.x + bounds.width / 2);
      const y = Math.round(bounds.y + bounds.height / 2);
      return document.elementFromPoint(x, y)?.closest(${JSON.stringify(selector)}) ? JSON.stringify([x, y]) : false;
    })()`, description);
    const [x, y] = JSON.parse(center);
    await send("input.performActions", { context, actions: [{ type: "pointer", id: "mouse", parameters: { pointerType: "mouse" }, actions: [{ type: "pointerMove", x, y }, { type: "pointerDown", button: 0 }, { type: "pointerUp", button: 0 }] }] });
  }

  async function addHandleKind(context) {
    const exists = key => `Boolean(document.querySelector(${JSON.stringify(`[role="treeitem"][data-ui-node-key=${JSON.stringify(key)}]`)}))`;
    const original = exists(edit.originalRowKey);
    if (!await evaluate(context, original)) {
      await click(context, '[data-tab-id="framework.panel.artifact"]', "The Artifact panel button did not receive pointer input");
      await waitFor(context, original, "The original handle kind did not appear in the Artifact panel");
    }
    const created = exists(edit.createdRowKey);
    assert.equal(await evaluate(context, created), false);
    const board = '[data-surface-id="window:block2d-board"][data-drawing-surface]';
    const available = await evaluate(context, `(() => {
      const node = document.querySelector(${JSON.stringify(board)});
      node?.focus();
      return document.activeElement === node;
    })()`);
    assert.equal(available, true, "The Firefox board needs keyboard focus");
    const modifier = process.platform === "darwin" ? "\uE03D" : "\uE009";
    const key = (type, value) => ({ type, value });
    const chord = [key("keyDown", modifier), key("keyDown", "p"), key("keyUp", "p"), key("keyUp", modifier)];
    const keyboard = actions => send("input.performActions", { context, actions: [{ type: "key", id: "keyboard", actions }] });
    await keyboard(chord);
    const commandInput = 'dialog [role="combobox"], [role="dialog"] [role="combobox"]';
    await waitFor(context, `document.activeElement?.matches(${JSON.stringify(commandInput)})`, "The command palette did not open");
    await keyboard(Array.from("Add Handle Kind", value => [key("keyDown", value), key("keyUp", value)]).flat());
    const command = '[data-command-item-id$=".addHandleKind"]';
    await click(context, command, "The command palette did not find an interactive Add Handle Kind");
    await waitFor(context, created, "The Firefox board did not publish the created handle kind");
    console.log("Firefox executed the actual Block 2D Add Handle Kind command");
  }

  const session = await send("session.new", { capabilities: {} });
  assert.equal(session.capabilities.browserName, "firefox");
  for (const [route, surface] of [["block2d", "board"], ["block3d", "world"], ["block5d", "world"]]) {
    const { context } = await send("browsingContext.create", { type: "tab" });
    try {
      const destination = new URL(`/${route}/`, origin);
      const editing = route === "block2d" && process.env.SEMIO_FIREFOX_STARTUP_EDIT === "1";
      if (editing) destination.searchParams.set("example", edit.example);
      await send("browsingContext.navigate", { context, url: destination.href, wait: "interactive" });
      const query = `JSON.stringify({ready:document.documentElement.dataset.semioOsReady ?? null,canvasMounted:!!document.querySelector(${JSON.stringify(`[data-surface-id="window:${route}-${surface}"] canvas`)}),guard:document.querySelector("[data-semio-edit-guard]")?.getAttribute("data-semio-edit-guard") ?? null})`;
      const limit = Date.now() + 35000;
      let observed;
      do {
        observed = JSON.parse(await evaluate(context, query));
        if (observed.ready === route && observed.canvasMounted) break;
        await sleep(200);
      } while (Date.now() < limit);
      console.log(JSON.stringify({ browser: session.capabilities.browserVersion, route, ...observed }));
      assert.equal(observed.ready, route);
      assert.equal(observed.canvasMounted, true);
      if (editing) await addHandleKind(context);
    } finally {
      await send("browsingContext.close", { context });
    }
  }
  await send("session.end", {});
} finally {
  socket?.close();
  browser.kill("SIGTERM");
  await closed;
}
