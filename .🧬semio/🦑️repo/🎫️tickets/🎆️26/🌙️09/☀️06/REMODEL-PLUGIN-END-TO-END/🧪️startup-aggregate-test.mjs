import assert from "node:assert/strict";
import { aggregateCoreResponses, aggregateShellScripts, settleResponseSamples } from "./🧪️startup-aggregate.mjs";
const parts = [{path:"parts/a.bin"}, {path:"parts/b.bin"}];
const rows = [
  {url:"http://localhost/parts/a.bin?h=1", startTime:1020, responseEnd:25, responseBodySize:8},
  {url:"http://localhost/parts/b.bin", startTime:1030, responseEnd:35, responseBodySize:null},
  {url:"http://localhost/other", startTime:1000, responseEnd:99, responseBodySize:100},
];
const got = aggregateCoreResponses(rows, parts, 1000);
assert.deepEqual([got.requests, got.observedBodyBytes, got.unknownBodySizes, got.firstRequestMs, got.lastResponseMs], [2, 8, 1, 20, 65]);
assert.deepEqual(aggregateCoreResponses([], parts, 1000), {requests:0, observedBodyBytes:0, unknownBodySizes:0, firstRequestMs:null, lastResponseMs:null, responses:[]});

const shell = aggregateShellScripts([
  {url:"http://localhost/assets/entry-v1.js", type:"script", startTime:1000, responseEnd:8, responseBodySize:120},
  {url:"http://localhost/assets/chunk-v1.js", type:"script", startTime:1005, responseEnd:-1, responseBodySize:null},
  {url:"http://localhost/assets/not-code.css", type:"stylesheet", startTime:1000, responseEnd:90, responseBodySize:900},
  {url:"http://example.test/assets/external.js", type:"script", startTime:1000, responseEnd:80, responseBodySize:810},
  {url:"http://localhost/plugin-modules/native.js", type:"script", startTime:1000, responseEnd:70, responseBodySize:710},
], "http://localhost", 1000);
assert.deepEqual([shell.requests, shell.observedBodyBytes, shell.unknownBodySizes, shell.firstRequestMs, shell.lastResponseMs], [2, 120, 1, 0, 8]);

assert.equal(await settleResponseSamples([Promise.resolve(), Promise.reject(Error("request ended without sizes"))], 100), true);
assert.equal(await settleResponseSamples([new Promise(() => {})], 5), false);
