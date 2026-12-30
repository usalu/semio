import { test, expect } from "bun:test";
import Ajv from "ajv";
import { runInNewContext } from "node:vm";
import cases from "./native-capabilities-fixture.json" with { type: "json" };
import { classifyCapabilitiesV1, browserSupportExpressionV1 } from "./native-capabilities.mjs";
import { browserSupportV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts";

const ajv = new Ajv();
const core = ajv.compile({type:"object",properties:Object.fromEntries(["worker","suspending","promising","streaming","decompression"].map(key=>[key,{const:true}])),required:["worker","suspending","promising","streaming","decompression"]});
const durable = ajv.compile({type:"object",properties:{indexedDB:{const:true},locks:{const:true}},required:["indexedDB","locks"]});
test("neutral cases agree with independent JSON Schema predicates", () => {
  for (const row of cases) {
    const expected = !core(row) ? "none" : durable(row) ? "full" : "unsaved";
    expect(expected, row.name).toBe(row.expected);
    expect(classifyCapabilitiesV1(row), row.name).toBe(expected);
    const Worker = class { constructor(_url, options) { if (row.worker) void options.type; } terminate() {} };
    const fn = () => {};
    const view = { Worker, WebAssembly: { Suspending: row.suspending ? fn : undefined, promising: row.promising ? fn : undefined, compileStreaming: row.streaming ? fn : undefined }, DecompressionStream: row.decompression ? fn : undefined, indexedDB: row.indexedDB ? {} : undefined, navigator: { locks: row.locks ? {} : undefined } };
    expect(browserSupportV1(view), row.name).toBe(expected);
  }
});

test("serialized authored predicate receives the evaluated browser window", () => {
  const Worker = class { constructor(_url, options) { void options.type; } terminate() {} };
  const fn = () => {};
  const window = { Worker, WebAssembly: { Suspending: fn, promising: fn, compileStreaming: fn }, DecompressionStream: fn, indexedDB: {}, navigator: { locks: {} } };
  expect(runInNewContext(browserSupportExpressionV1(browserSupportV1), {window})).toBe(browserSupportV1(window));
  expect(runInNewContext(browserSupportExpressionV1(browserSupportV1), {window})).toBe("full");
});
