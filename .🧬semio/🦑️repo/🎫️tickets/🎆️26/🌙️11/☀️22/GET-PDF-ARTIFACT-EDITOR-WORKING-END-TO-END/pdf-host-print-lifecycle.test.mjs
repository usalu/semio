import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";
import { DatabaseSync } from "node:sqlite";
import { createRequire } from "node:module";
import { test } from "node:test";

const { parse } = createRequire(resolve("package.json"))("parse5");
const directory = resolve(process.argv[2] ?? "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🖨️print");
const { lifecycle: cases } = JSON.parse(await readFile(join(directory, "🧪️tests", "🔣️.json"), "utf8"));
const { browserHostPrinterV1 } = await import(pathToFileURL(join(directory, "🟦️.ts")).href);

function fixture(operation) {
  const events = new Map(), viewEvents = new Map();
  const records = { printed: 0, removed: 0 };
  const frame = {
    setAttribute() {},
    style: {},
    addEventListener(type, cb) { events.set(type, cb); },
    removeEventListener(type) { events.delete(type); },
    remove() { records.removed++; },
    contentDocument: {
      querySelectorAll: () => {
        const images = [];
        const queue = [parse(frame.srcdoc)];
        for (const node of queue) {
          if (node.tagName === "img") {
            const extent = operation === "image-error" ? 0 : 32;
            images.push({ complete: true, naturalWidth: extent, naturalHeight: extent, getAttribute: name => node.attrs.find(attribute => attribute.name === name)?.value ?? null });
          }
          queue.push(...(node.childNodes ?? []));
        }
        return images;
      },
    },
    contentWindow: operation === "no-window" ? null : {
      addEventListener(type, cb) { viewEvents.set(type, cb); },
      removeEventListener(type) { viewEvents.delete(type); },
      focus() {
        if (operation === "focus-throws") throw Error("focus unavailable");
      },
      print() {
        records.printed++;
        if (operation === "print-throws") throw Error("print unavailable");
      },
    },
  };
  return {
    records,
    html: () => frame.srcdoc,
    dispatch: type => {
      const ownedEvents = type === "afterprint" ? viewEvents : events;
      const event = ownedEvents.get(type);
      ownedEvents.delete(type);
      event?.();
    },
    host: {
      createElement: () => frame,
      body: { append() { if (operation === "append-throws") throw Error("frame unavailable"); } },
    },
  };
}

for (const row of cases) test(row.name, async ({ mock }) => {
  mock.timers.enable({ apis: ["setTimeout"] });
  const sql = new DatabaseSync(":memory:");
  try {
    const { reply, printed, removed } = sql.prepare("SELECT ? = 'ready' AS reply, ? IN ('ready', 'print-throws') AS printed, 1 AS removed")
      .get(row.operation, row.operation);
    assert.deepEqual([Boolean(reply), printed, removed], [row.reply, row.printed, row.removed]);
    const simulated = fixture(row.operation);
    const completion = browserHostPrinterV1(simulated.host).print(["<svg xmlns='http://www.w3.org/2000/svg'/>"], () => true)
      .then(reply => ({ reply }), () => ({ reply: "rejected" }));
    if (["ready", "no-window", "image-error"].includes(row.operation) || row.operation.endsWith("-throws") && row.operation !== "append-throws") {
      assert.doesNotThrow(() => simulated.dispatch("load"));
    } else if (row.operation === "frame-error") simulated.dispatch("error");
    else if (["timeout", "late-load"].includes(row.operation)) mock.timers.tick(60_000);
    if (row.operation === "late-load") simulated.dispatch("load");
    const result = await Promise.race([completion, new Promise(done => queueMicrotask(() => queueMicrotask(() => done({ reply: "pending" }))))]);
    if (row.operation === "ready") {
      assert.equal(simulated.records.removed, 0);
      simulated.dispatch("afterprint");
    }
    assert.equal(result.reply, row.reply);
    assert.deepEqual(simulated.records, { printed: row.printed, removed: row.removed });
  } finally { sql.close(); }
});

// 📄️ A live Node Blob reader and an independent HTML parser witness the print source contract.
test("print sheets use individual inert SVG resources and release them after printing", async () => {
  const simulated = fixture("ready");
  const pages = ["<svg xmlns='http://www.w3.org/2000/svg'><title>Page eins</title></svg>",
    "<svg xmlns='http://www.w3.org/2000/svg'><title>Page zwei ä</title></svg>"];
  const result = browserHostPrinterV1(simulated.host).print(pages, () => true);
  try {
    const nodes = [parse(simulated.html())], sources = [];
    for (let cursor = 0; cursor < nodes.length; cursor++) {
      const node = nodes[cursor];
      assert.notEqual(node.tagName, "svg");
      if (node.tagName === "img") sources.push(node.attrs.find(attribute => attribute.name === "src").value);
      nodes.push(...(node.childNodes ?? []));
    }
    assert.equal(sources.length, pages.length);
    assert.ok(sources.every(url => url.startsWith("blob:")));
    for (const [index, url] of sources.entries()) {
      const resource = await fetch(url);
      assert.equal(resource.headers.get("content-type"), "image/svg+xml");
      assert.equal(await resource.text(), pages[index]);
    }
    simulated.dispatch("load");
    assert.equal(await result, true);
    simulated.dispatch("afterprint");
    for (const url of sources) await assert.rejects(fetch(url));
  } finally { simulated.dispatch("error"); }
});

test("printing releases resources allocated before a setup failure", async ({ mock }) => {
  const simulated = fixture("ready"), created = [];
  const create = URL.createObjectURL;
  mock.method(URL, "createObjectURL", (blob) => {
    if (created.length > 0) throw Error("resource unavailable");
    const url = create(blob);
    created.push(url);
    return url;
  });
  const result = browserHostPrinterV1(simulated.host).print(["<svg/>", "<svg/>"], () => true);
  try {
    assert.equal(await Promise.race([result, Promise.resolve("pending")]), false);
    assert.equal(created.length, 1);
    await assert.rejects(fetch(created[0]));
    assert.equal(simulated.records.removed, 1);
  } finally { simulated.dispatch("error"); }
});

test("print refuses a request without a live owner before preparing the frame", async () => {
  const simulated = fixture("ready");
  const result = browserHostPrinterV1(simulated.host).print(["<svg/>"], () => false);
  try {
    assert.equal(await Promise.race([result, Promise.resolve("pending")]), false);
    assert.equal(simulated.html(), undefined);
    assert.deepEqual(simulated.records, { printed: 0, removed: 0 });
  } finally { simulated.dispatch("error"); }
});

test("print refuses a frame loaded after its owner relinquished the document", async () => {
  const simulated = fixture("ready");
  let current = true;
  const result = browserHostPrinterV1(simulated.host).print(["<svg/>"], () => current);
  assert.ok(simulated.html());
  try {
    current = false;
    simulated.dispatch("load");
    assert.equal(await Promise.race([result, Promise.resolve("pending")]), false);
    assert.deepEqual(simulated.records, { printed: 0, removed: 1 });
  } finally { simulated.dispatch("afterprint"); }
});
