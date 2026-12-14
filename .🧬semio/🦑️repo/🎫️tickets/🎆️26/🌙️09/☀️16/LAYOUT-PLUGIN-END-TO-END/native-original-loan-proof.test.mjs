import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { originalLoanProof } from "./native-original-loan-proof.mjs";

const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔃️sync/🔖️identity-and-types/📦️original-diagnostic.json", "utf8"));
const owner = "0".repeat(64);
const identity = `request=${fixture.request} instance=${fixture.instance} generation=${fixture.generation} owner=${owner} document=${fixture.documentDigest} link=${fixture.linkDigest} selector=${fixture.selectorDigest} source=${fixture.source}`;
const socket = "a".repeat(64);
const shell = (stage, range = "") => `[TRACE] canvas-original stage=${stage} ${identity}${range}${stage === "open" ? "" : ` socket=${socket}`}`;
const hub = JSON.stringify({ level: "debug", event: "server.document.original-authorized", outcome: "ok", requestId: String(fixture.request), detail: `document=${fixture.documentDigest} link=${fixture.linkDigest} frontier=${fixture.frontierDigest} ordinal=${fixture.frontierOrdinal} commit=${fixture.frontierCommit} source=${fixture.source} length=5 socket=${socket}` });
const lifecycle = [shell("open"), shell("opened", " offset=0 length=5"), shell("page", " offset=0 length=3"), shell("page", " offset=3 length=2"), shell("verified", " offset=0 length=5"), shell("closed-verified")];

test("isolated Hub authorization binds one mounted owner's complete original loan", () => {
  const result = originalLoanProof(lifecycle, [hub], 3n);
  assert.equal(result.length, 1);
  assert.equal(result[0].request, String(fixture.request));
  assert.equal(result[0].frontier, fixture.frontierDigest);
  assert.equal(result[0].pages, 2);
  assert.equal(result[0].bytes, "5");
  assert.equal(result[0].selector, fixture.selectorDigest);
});

test("missing terminal, range gaps and ambiguous repeated identities cannot prove a loan", () => {
  assert.deepEqual(originalLoanProof(lifecycle.slice(0, -1), [hub], 3n), []);
  assert.deepEqual(originalLoanProof(lifecycle.map((line) => line.replace("offset=3 length=2", "offset=4 length=2")), [hub], 3n), []);
  assert.deepEqual(originalLoanProof(lifecycle, [hub, hub], 3n), []);
  assert.deepEqual(originalLoanProof(lifecycle, [hub], 2n), []);
  assert.deepEqual(originalLoanProof(lifecycle.flatMap((line) => [line, line.replace(owner, "1".repeat(64))]), [hub], 3n), []);
});

test("same socket is required for every page and terminal",()=>{
 assert.deepEqual(originalLoanProof(lifecycle,[hub.replace(socket,"b".repeat(64))],3n),[]);
 assert.deepEqual(originalLoanProof(lifecycle.map((line,i)=>i===3?line.replace(socket,"b".repeat(64)):line),[hub],3n),[]);
 assert.deepEqual(originalLoanProof(lifecycle.map((line,i)=>i===5?line.replace(socket,"b".repeat(64)):line),[hub],3n),[]);
});
