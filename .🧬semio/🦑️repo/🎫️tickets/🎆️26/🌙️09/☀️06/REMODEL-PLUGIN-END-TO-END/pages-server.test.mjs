/** 🧪 Checks each local Pages server reports the exact listener it acquired. */
import assert from "node:assert/strict";
import { get } from "node:http";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "bun:test";
import { servePagesV1 } from "./📜️pages-server.mjs";
import receiptCases from "./🧫️pages-receipt-serving.json" with { type: "json" };

const serverPath = join(import.meta.dir, "📜️pages-server.mjs");
const generated = join(import.meta.dir, "🗑️generated");
await mkdir(generated, { recursive: true });

async function listening(child) {
  const reader = child.stdout.getReader();
  const decoder = new TextDecoder();
  let output = "";
  let timer;
  const deadline = new Promise((_, reject) => { timer = setTimeout(() => reject(Error("server did not report its listener")), 3000); });
  try {
    for (;;) {
      const { value, done } = await Promise.race([reader.read(), deadline]);
      if (done) break;
      output += decoder.decode(value, { stream: true });
      const match = /^PAGES_ORIGIN (http:\/\/127\.0\.0\.1:[1-9]\d*\/)\r?$/mu.exec(output);
      if (match) return new URL(match[1]);
    }
    throw Error("server did not report its listener");
  } finally {
    clearTimeout(timer);
    reader.releaseLock();
  }
}

function readPage(origin) {
  return new Promise((resolve, reject) => {
    get(origin, (response) => {
      let text = "";
      response.setEncoding("utf8").on("data", (part) => { text += part; });
      response.on("end", () => resolve([response.statusCode, text]));
      response.on("error", reject);
    }).on("error", reject);
  });
}

test("ephemeral Pages listeners identify their own served candidate", async () => {
  const first = await mkdtemp(join(generated, "pages-a-"));
  const second = await mkdtemp(join(generated, "pages-b-"));
  const children = [];
  try {
    await Promise.all([writeFile(join(first, "index.html"), "first"), writeFile(join(second, "index.html"), "second")]);
    for (const root of [first, second]) {
      children.push(Bun.spawn([process.execPath, serverPath, root, "0"], { stdout: "pipe", stderr: "inherit" }));
    }
    const [a, b] = await Promise.all(children.map(listening));
    assert.notEqual(a.port, b.port);
    assert.deepEqual(await Promise.all([readPage(a), readPage(b)]), [[200, "first"], [200, "second"]]);
  } finally {
    for (const child of children) child.kill();
    await Promise.all(children.map(child => child.exited));
    await Promise.all([first, second].map(root => rm(root, { recursive: true, force: true })));
  }
}, 6000);

test("receipt-pinned Pages serves only observed exact bytes and reports a transient change", async () => {
  const root = await mkdtemp(join(generated, "pages-pin-"));
  await mkdir(join(root, "example"));
  for (const { path, body } of receiptCases.files) await writeFile(join(root, path), body);
  await writeFile(join(root, "unlisted.js"), "unlisted payload");
  const faults = [];
  const server = servePagesV1(root, 0, { files: receiptCases.files, fault: error => faults.push(error) });
  const read = ({ path }) => readPage(new URL(path, server.url));
  try {
    for (const entry of [receiptCases.landing, receiptCases.example, receiptCases.unknown]) {
      assert.deepEqual(await read(entry), [entry.status, entry.body]);
    }
    await writeFile(join(root, "index.html"), receiptCases.changed.replacement);
    const [status, refused] = await read(receiptCases.changed);
    assert.equal(status, receiptCases.changed.status);
    assert.notEqual(refused, receiptCases.changed.replacement);
    assert.equal(faults.length, 1);
    assert.match(faults[0].message, /index.html/u);
    await writeFile(join(root, "index.html"), receiptCases.landing.body);
    assert.deepEqual(await read(receiptCases.landing), [200, receiptCases.landing.body]);
    assert.equal(faults.length, 1);
  } finally {
    await server.stop(true);
    await rm(root, { recursive: true, force: true });
  }
});
