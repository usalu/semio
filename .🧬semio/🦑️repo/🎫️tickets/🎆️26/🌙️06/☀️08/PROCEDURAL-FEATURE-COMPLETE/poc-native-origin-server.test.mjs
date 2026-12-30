import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { request } from "node:http";
import { dirname, join, relative } from "node:path";
import { test } from "node:test";
import Ajv from "ajv";
import { openNativeOriginV1 } from "./poc-native-origin-server.mjs";

const fixture = JSON.parse(await readFile(new URL("./poc-native-origin-server.json", import.meta.url), "utf8"));
const validate = new Ajv().compile({
  type: "array", minItems: 1, items: {
    type: "object", properties: {
      path: { type: "string", pattern: "^/" }, status: { type: "integer", enum: [200, 403, 404] },
      body: { type: "string" }, method: { enum: ["HEAD"] }, length: { type: "integer", minimum: 0 },
    },
    required: ["path", "status", "body"], additionalProperties: false,
  },
});

test("the native loopback separates Pages root from the staged app and never serves a symlink ancestor", async () => {
  assert(validate(fixture), JSON.stringify(validate.errors));
  const generated = new URL("./🗑️generated/", import.meta.url);
  await mkdir(generated, { recursive: true });
  const scratch = await mkdtemp(new URL("native-origin-", generated));
  const parent = join(scratch, "parent"), stage = join(scratch, "stage");
  const recorded = [];
  let server;
  try {
    for (const [path, content] of [
      [join(parent, "index.html"), "parent index"], [join(parent, "sw.js"), "parent worker"],
      [join(parent, "404.html"), "parent missing"], [join(stage, "index.html"), "stage index"],
      [join(stage, "assets", "entry.js"), "stage entry"], [join(stage, "404.html"), "stage missing"],
    ]) {
      await mkdir(dirname(path), { recursive: true });
      await writeFile(path, content);
    }
    await symlink(parent, join(stage, "escape"), process.platform === "win32" ? "junction" : "dir");
    server = await openNativeOriginV1({ root: stage, pagesRoot: parent, mount: "/candidate/" }, {
      record: (path, length) => recorded.push([relative(stage, path).replaceAll("\\", "/"), length]),
    });
    for (const expected of fixture) {
      const observed = await new Promise((accept, reject) => {
        const response = request({ hostname: server.url.hostname, port: server.url.port, path: expected.path, method: expected.method }, (incoming) => {
          const chunks = [];
          incoming.on("data", (chunk) => chunks.push(chunk));
          incoming.once("error", reject);
          incoming.once("end", () => accept({
            status: incoming.statusCode, body: Buffer.concat(chunks).toString("utf8"), length: incoming.headers["content-length"],
          }));
        });
        response.once("error", reject);
        response.end();
      });
      assert.equal(observed.status, expected.status, expected.path);
      assert.equal(observed.body, expected.body, expected.path);
      if (expected.length !== undefined) assert.equal(Number(observed.length), expected.length, expected.path);
    }
    assert.deepEqual(recorded, [["index.html", 11], ["assets/entry.js", 11]]);
    assert.equal(await server.stageFile("/sw.js"), undefined);
    assert.equal(await server.stageFile("/candidate/escape/sw.js"), undefined);
    assert.equal(await readFile(await server.stageFile("/candidate/"), "utf8"), "stage index");
  } finally {
    try { await server?.close(); }
    finally { await rm(scratch, { recursive: true, force: true }); }
  }
});
