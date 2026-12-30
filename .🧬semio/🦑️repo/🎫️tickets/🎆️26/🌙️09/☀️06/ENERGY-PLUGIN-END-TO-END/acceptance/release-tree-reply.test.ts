import {expect, test} from "bun:test";
import {mkdirSync, mkdtempSync, rmSync} from "node:fs";
import {join, resolve} from "node:path";
import {runInNewContext} from "node:vm";
import Ajv2020 from "ajv/dist/2020";
import {writeStaticSiteStorageWorker} from "../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/🟦️.ts";
import law from "./release-tree-reply.json";
import {readReleaseTreeReply} from "./release-tree-reply.ts";

test("the published worker identifies its active and retained trees before the capability tag", async () => {
  const generated = resolve(import.meta.dirname, "../🗑️generated");
  mkdirSync(generated, {recursive: true});
  const root = mkdtempSync(join(generated, "release-reply-"));
  const trees = [...law.active, ...law.retained];
  try {
    await writeStaticSiteStorageWorker(root, {trees, large: {}}, "");
    type Message = {data: string; ports: {postMessage: (value: unknown) => void}[]};
    const listeners = new Map<string, (event: Message) => void>();
    runInNewContext(await Bun.file(join(root, "storage-worker.js")).text(), {
      addEventListener: (name: string, handler: (event: Message) => void) => listeners.set(name, handler),
      location: {origin: "http://localhost"}, console, URL, TextEncoder, TextDecoder, Uint8Array, Uint32Array, AbortController, Response, Request, Headers, crypto,
    });
    let reply: unknown;
    listeners.get("message")!({data: "semio.release", ports: [{postMessage: value => {reply = value;}}]});
    expect(reply).toEqual([...trees, law.capability]);
    expect(readReleaseTreeReply(reply)).toEqual(trees);
  } finally {
    rmSync(root, {recursive: true, force: true});
  }
});

test("release replies follow the independent positional and uniqueness schema", () => {
  const schema = new Ajv2020().compile({
    type: "array", minItems: 2, uniqueItems: true,
    items: {anyOf: [{type: "string", pattern: law.pattern}, {const: law.capability}]},
  });
  const valid = [...law.active, law.capability];
  for (const reply of [valid, ...law.invalid]) {
    const accepted = schema(reply) && Array.isArray(reply) && reply.at(-1) === law.capability;
    expect(readReleaseTreeReply(reply) !== null).toBe(accepted);
  }
});
