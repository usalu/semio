import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { once } from "node:events";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import assert from "node:assert/strict";
import Ajv from "ajv";
import { createReleasePreviewServer } from "./📦️release-preview-server.mjs";

const root = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(readFileSync(join(root, "🧫️release-monitor.json"), "utf8"));
test("release monitor plan is unpublished and includes exact capture and evidence steps", () => {
  const check = new Ajv().compile({ type: "object", required: ["stageFlags", "steps", "publication", "stagedPublishArguments"], additionalProperties: false, properties: { stageFlags: { type: "array", items: { type: "string" }, minItems: 3 }, steps: { type: "array", items: { type: "string" }, minItems: 6, maxItems: 6 }, publication: { const: false }, stagedPublishArguments: { type: "array", items: { type: "string" }, minItems: 2, maxItems: 2 } } });
  assert.equal(check(fixture), true);
  const run = spawnSync(process.execPath, [join(root, "🐍️qualify-note-release.mjs"), "--plan"], { encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const plan = JSON.parse(run.stdout);
  assert.equal(plan.publication, fixture.publication);
  assert.deepEqual(plan.steps.map(step => step[0]), fixture.steps);
  for (const flag of fixture.stageFlags) assert.ok(plan.steps[0][1].includes(flag));
  assert.ok(plan.steps.every(([, args]) => !args.includes("publish")));
  const refused = spawnSync(process.execPath, [join(root, "🐍️qualified-browser-run.mjs"), "9"], { encoding: "utf8" });
  assert.notEqual(refused.status, 0);
  assert.match(refused.stderr, /expected browser step/u);
});

test("Pages staging is an explicit terminal step tied to the qualified artifact", () => {
  const request = ["--plan", "--stage-pages"];
  const run = spawnSync(process.execPath, [join(root, "🐍️qualify-note-release.mjs"), ...request], { encoding: "utf8" });
  assert.equal(run.status, 0, run.stderr);
  const plan = JSON.parse(run.stdout);
  assert.equal(plan.publication, true);
  assert.deepEqual(plan.steps.slice(0, -1).map(step => step[0]), fixture.steps);
  assert.deepEqual(plan.steps.at(-1)[1].slice(-2), fixture.stagedPublishArguments);
});

test("the release HTTP server preserves exact binary payloads, headers and HEAD", async () => {
  const generated = join(root, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const path = mkdtempSync(join(generated, "preview-server-"));
  const server = createReleasePreviewServer(path);
  try {
    const vectors = JSON.parse(readFileSync(join(root, "🧫️release-preview-server.json"), "utf8"));
    for (const { file, hex } of vectors) writeFileSync(join(path, file), Buffer.from(hex, "hex"));
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const base = `http://127.0.0.1:${server.address().port}`;
    for (const { url, hex, mime } of vectors) {
      const bytes = Buffer.from(hex, "hex");
      const get = await fetch(base + url);
      assert.equal(get.status, 200);
      assert.equal(get.headers.get("content-type"), mime);
      assert.equal(get.headers.get("content-length"), String(bytes.length));
      assert.deepEqual(Buffer.from(await get.arrayBuffer()), bytes);
      const head = await fetch(base + url, { method: "HEAD" });
      assert.equal(head.status, 200);
      assert.equal(head.headers.get("content-length"), String(bytes.length));
      assert.equal((await head.arrayBuffer()).byteLength, 0);
    }
    assert.equal((await fetch(base + "/missing")).status, 404);
    assert.equal((await fetch(base + "/", { method: "POST" })).status, 405);
  } finally {
    await new Promise(resolve => server.close(resolve));
    rmSync(path, { force: true, recursive: true });
  }
});

test("checkout preview only serves current managed inventory", async () => {
  const fixture = JSON.parse(readFileSync(join(root, "🧫️pages-preview-managed.json"), "utf8"));
  const path = mkdtempSync(join(root, "🗑️generated", "pages-preview-"));
  const server = createReleasePreviewServer(path, { managedOnly: true });
  const update = entries => writeFileSync(join(path, "site-release.json"), JSON.stringify({ entries }));
  try {
    for (const [name, content] of Object.entries(fixture.files)) {
      const file = join(path, name);
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, content);
    }
    update(fixture.entries);
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    const verify = async ([route, expected]) => {
      const response = await fetch(`http://127.0.0.1:${server.address().port}${route}`);
      assert.equal(response.status, expected === null ? 404 : 200, route);
      assert.equal(await response.text(), expected ?? "", route);
    };
    for (const check of fixture.checks) await verify(check);
    update(fixture.next);
    for (const check of fixture.after) await verify(check);
    const response = await fetch(`http://127.0.0.1:${server.address().port}/site-release.json`);
    assert.deepEqual((await response.json()).entries, fixture.next);
  } finally {
    await new Promise(resolve => server.close(resolve));
    rmSync(path, { recursive: true, force: true });
  }
});
