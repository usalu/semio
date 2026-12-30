import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { EventEmitter } from "node:events";
import { readFile } from "node:fs/promises";
import { extname, join } from "node:path";
import vm from "node:vm";

const source = await readFile(new URL("./verify-deployed-pdf-edge.mjs", import.meta.url), "utf8");
const runnable = source.replace(/^import .* from "node:[^"]+";\n/gmu, "");
assert.notEqual(runnable, source);
const html = Buffer.from("<!doctype html><title>fixture</title>");
const script = Buffer.from("export const ready = true;\n");
const inventory = Object.fromEntries([["index.html", html], ["assets/main.js", script]].map(([path, bytes]) => [path, createHash("sha256").update(bytes).digest("hex")]));

async function check(mode) {
  const logged = [], paths = [], process = { argv: ["node", "edge", "/fixture"], exitCode: 0 };
  const assets = { "/index.html": html, "/assets/main.js": script, "/": html };
  class Agent { destroy() {} }
  const get = (options, callback) => {
    const request = new EventEmitter();
    paths.push({ path: options.path, host: options.headers.host, encoding: options.headers["accept-encoding"] });
    queueMicrotask(() => {
      const response = new EventEmitter();
      response.statusCode = mode === "redirect" && options.path === "/" ? 301 : 200;
      response.headers = { "content-type": options.path.endsWith(".js") ? "application/javascript" : "text/html" };
      if (mode === "wrong-type" && options.path.endsWith(".js")) response.headers["content-type"] = "text/plain";
      response.destroy = error => response.emit("error", error);
      callback(response);
      const original = assets[options.path];
      const bytes = mode === "wrong-digest" && options.path === "/index.html" ? Buffer.from("x".repeat(original.length)) :
        mode === "truncated" && options.path === "/" ? original.subarray(0, -1) :
        mode === "excess" && options.path === "/" ? Buffer.concat([original, Buffer.from("x")]) : original;
      response.emit("data", bytes);
      if (bytes.length <= original.length) response.emit("end");
    });
    return request;
  };
  const readFileMock = async path => path.endsWith("CNAME") ? "pdf.semio-tech.com\n" : JSON.stringify(inventory);
  const stat = async path => ({ size: path.endsWith("index.html") ? html.length : script.length });
  const context = { createHash, resolve4: async () => ["192.0.2.1"], readFile: readFileMock, stat, Agent, get, extname, join, process, AbortSignal, console: { log: value => logged.push(value) } };
  await new vm.Script("(async()=>{\n" + runnable + "\n})()").runInNewContext(context);
  const result = JSON.parse(logged.at(-1));
  assert.equal(result.routes, 3);
  assert.deepEqual(paths.map(x => x.path).sort(), ["/", "/assets/main.js", "/index.html"]);
  assert.ok(paths.every(x => x.host === "pdf.semio-tech.com" && x.encoding === "identity"));
  return { result, exitCode: process.exitCode };
}

for (const mode of ["valid", "redirect", "wrong-type", "wrong-digest", "truncated", "excess"]) {
  const { result, exitCode } = await check(mode);
  assert.equal(result.pass, mode === "valid", mode);
  assert.equal(exitCode, mode === "valid" ? 0 : 1, mode);
}
console.log("real verifier: valid accepted; redirect, wrong MIME, wrong digest, truncated and excess rejected");
