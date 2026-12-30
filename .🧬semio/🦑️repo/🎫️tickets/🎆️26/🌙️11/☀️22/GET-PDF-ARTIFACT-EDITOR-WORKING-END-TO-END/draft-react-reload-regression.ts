import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import * as checkpoint from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/💾️draft-checkpoint/🟦️.ts";
import { inputCommitReceiptMatchesPublicationV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🎯️input-ledger/🟦️.ts";

const req = createRequire(process.cwd() + "/package.json");
const React = req("react"), { createRoot } = req("react-dom/client"), { JSDOM } = req("jsdom");
const dom = new JSDOM("<!doctype html><div id='root'></div>", {url:"http://localhost/"});
Object.assign(globalThis, { window:dom.window, document:dom.window.document, sessionStorage:dom.window.sessionStorage, IS_REACT_ACT_ENVIRONMENT:true });

const source = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx", "utf8");
const fixture = readFileSync(new URL("./draft-hook-order-regression.ts", import.meta.url), "utf8");
const begin = source.indexOf("type DraftPending ="), end = source.indexOf("function inputDraftScope(", begin);
assert.ok(begin >= 0 && end > begin);
const transformStart = fixture.indexOf("let extracted ="), transformEnd = fixture.indexOf("\nconst receipt =", transformStart);
assert.ok(transformStart >= 0 && transformEnd > transformStart);
const transform = new Bun.Transpiler({ loader:"ts" }).transformSync(fixture.slice(transformStart, transformEnd) + "\nreturn code;");
const code = new Function("source", "begin", "end", "assert", "Bun", "process", transform)(source, begin, end, assert, Bun, process);
const hook = new Function("useState","useRef","useEffect","browserDraftStorageV1","checkpointOutcomeV1",
  "discardPublishedCheckpointV1","readCheckpointV1","writeCheckpointV1","inputCommitReceiptMatchesPublicationV1",
  "INPUT_COMMIT_CAPACITY_V1", code + "\nreturn useCommitDraft;")(
    React.useState,React.useRef,React.useEffect,() => sessionStorage,checkpoint.checkpointOutcomeV1,
    checkpoint.discardPublishedCheckpointV1,checkpoint.readCheckpointV1,checkpoint.writeCheckpointV1,
    inputCommitReceiptMatchesPublicationV1,32);
const candidate = process.argv.includes("--candidate");
const trace = process.argv.includes("--trace");
(globalThis as any).__draftTrace = (...parts: unknown[]) => console.log("TRACE", JSON.stringify(parts));
const receipt = (revision: string) => ({ kind:"applied", inputSeq:1, commit:{revision,operation:"1"} });

async function run(order: "publication-first" | "receipt-first", kind: "own" | "queued" | "foreign" | "foreign-same" | "discard", strict: boolean) {
  sessionStorage.clear();
  let published = "A", revision = "1", output: any, resolve!: (value: any) => void, sends = 0;
  let owner = {};
  const send = () => { sends++; return new Promise(r => { resolve = r; }); };
  const host = document.getElementById("root")!;
  let root = createRoot(host);
  function Probe() { output = hook(published,"scope","guard",revision,send,(x: string)=>x,owner,"key"); return React.createElement("span", null, output[0]); }
  const render = async () => { await React.act(async () => { root.render(strict ? React.createElement(React.StrictMode, null, React.createElement(Probe)) : React.createElement(Probe)); }); };
  await render();
  await React.act(async () => { output[1]("B"); });
  await React.act(async () => { output[2]("B"); });
  assert.equal(sends,1);
  await React.act(async () => { output[1]("C"); });
  assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"key"), {base:"A",draft:"C"});
  if (kind === "queued") { await React.act(async () => { output[2]("C"); }); assert.equal(sends,1); }
  if (kind === "discard") await React.act(async () => { output[3](); });
  const publish = async () => {
    published = kind === "foreign" ? "X" : "B";
    revision = kind === "foreign" || kind === "foreign-same" ? "3" : "2";
    await render();
  };
  if (order === "publication-first") { await publish(); await React.act(async () => { resolve(receipt("2")); }); }
  else { await React.act(async () => { resolve(receipt("2")); }); await publish(); }
  if (kind === "discard") {
    assert.equal(checkpoint.readCheckpointV1(sessionStorage,"key"),null);
    await React.act(async () => root.unmount());
    return;
  }
  const own = kind === "own" || kind === "queued";
  assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"key"),{base:candidate && own ? "B" : "A",draft:"C"},order + "/" + kind);
  assert.equal(output[4],!own);
  if (kind === "queued") assert.equal(sends,2);
  await React.act(async () => root.unmount());
  owner = {};
  const beforeRemount = sends;
  root = createRoot(host);
  await render();
  assert.equal(output[0],"C",order + "/" + kind + " remount draft");
  assert.equal(output[4],!(candidate && own),order + "/" + kind + " remount conflict");
  assert.equal(sends, beforeRemount + Number(candidate && own), order + "/" + kind + " recovery dispatch");
  await React.act(async () => root.unmount());
}

if (!trace) for (const strict of [false,true]) for (const order of ["publication-first","receipt-first"] as const)
  for (const kind of ["own","queued","foreign","foreign-same","discard"] as const) await run(order,kind,strict);

async function advanced(strict: boolean, mode: "triple" | "revisit" | "revisit-queued" | "revisit-foreign" | "rapid" | "batched" | "successor-foreign" | "successor-refused" | "successor-discard" | "input-refusal" | "owner-switch" | "storage-refusal") {
  sessionStorage.clear();
  let published = "A", revision = "1", output: any, owner = {}, key = "old";
  const resolvers: ((value:any) => void)[] = [];
  const send = () => new Promise(resolve => resolvers.push(resolve));
  const host = document.createElement("div");
  document.body.appendChild(host);
  const root = createRoot(host);
  function Probe() { output = hook(published,"scope","guard",revision,send,(x:string)=>x,owner,key); return React.createElement("span", null, output[0]); }
  const paint = () => root.render(strict ? React.createElement(React.StrictMode,null,React.createElement(Probe)) : React.createElement(Probe));
  await React.act(async () => paint());
  await React.act(async () => output[1]("B"));
  await React.act(async () => output[2]("B"));
  assert.equal(resolvers.length,1);
  if (mode === "revisit" || mode === "revisit-queued" || mode === "revisit-foreign") {
    await React.act(async () => output[1]("A"));
    assert.equal(checkpoint.readCheckpointV1(sessionStorage,"old"),null);
    if (mode === "revisit-queued") await React.act(async () => output[2]("A"));
    await React.act(async () => { published=mode === "revisit-foreign" ? "X" : "B"; revision=mode === "revisit-foreign" ? "3" : "2"; paint(); });
    await React.act(async () => resolvers[0](receipt("2")));
    assert.equal(output[0],mode === "revisit-queued" ? "A" : published);
    assert.equal(checkpoint.readCheckpointV1(sessionStorage,"old"),null);
    if (mode === "revisit-queued") assert.equal(resolvers.length,2);
  } else if (mode === "owner-switch") {
    await React.act(async () => { owner = {}; key = "new"; published = "X"; revision = "9"; paint(); });
    await React.act(async () => output[1]("Y"));
    await React.act(async () => resolvers[0](receipt("2")));
    assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"new"),{base:"X",draft:"Y"});
    assert.equal(output[0],"Y");
  } else if (mode === "storage-refusal") {
    const original = dom.window.Storage.prototype.setItem;
    dom.window.Storage.prototype.setItem = function() { throw new Error("quota"); };
    try {
      await React.act(async () => output[1]("C"));
      assert.equal(output[0],"C");
      await React.act(async () => { published="B"; revision="2"; paint(); });
      await React.act(async () => resolvers[0](receipt("2")));
      assert.equal(output[0],"C");
      assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"old"),null);
    } finally { dom.window.Storage.prototype.setItem = original; }
  } else if (mode === "triple") {
    for (const value of ["C","D"]) { await React.act(async () => output[1](value)); await React.act(async () => output[2](value)); }
    await React.act(async () => output[1]("E"));
    const { flushSync } = req("react-dom");
    await React.act(async () => {
      for (let i=0;i<3;i++) {
        const value=["B","C","D"][i], rev=String(i+2);
        flushSync(() => { published=value; revision=rev; paint(); });
        assert.ok(resolvers[i]); resolvers[i](receipt(rev));
        await Promise.resolve(); await Promise.resolve();
      }
    });
    assert.equal(output[0],"E");
    assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"old"),{base:candidate?"D":"A",draft:"E"});
  } else if (mode === "input-refusal") {
    await React.act(async () => output[1]("C"));
    await React.act(async () => resolvers[0]({kind:"refused", inputSeq:1, draftDisposition:"discard"}));
    assert.equal(output[0],"C");
    assert.equal(output[4],true);
    assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"old"),{base:"A",draft:"C"});
  } else {
    await React.act(async () => output[1]("C"));
    await React.act(async () => output[2]("C"));
    await React.act(async () => output[1]("D"));
    if (["batched","successor-foreign","successor-refused","successor-discard"].includes(mode)) {
      const { flushSync } = req("react-dom");
      await React.act(async () => {
        flushSync(() => { published="B"; revision="2"; paint(); });
        resolvers[0](receipt("2"));
        await Promise.resolve(); await Promise.resolve();
        assert.equal(resolvers.length,2);
        flushSync(() => { published="C"; revision=mode === "successor-foreign" ? "4" : "3"; paint(); });
        if (mode === "successor-discard") flushSync(() => output[3]());
        resolvers[1](mode === "successor-refused" ? {kind:"refused", inputSeq:2, draftDisposition:"discard"} : receipt("3"));
        await Promise.resolve(); await Promise.resolve();
      });
    } else {
      await React.act(async () => { published="B"; revision="2"; paint(); });
      await React.act(async () => resolvers[0](receipt("2")));
      assert.equal(resolvers.length,2);
      await React.act(async () => { published="C"; revision="3"; paint(); });
      await React.act(async () => resolvers[1](receipt("3")));
    }
    if (mode === "successor-discard") {
      assert.equal(output[0],"C");
      assert.equal(checkpoint.readCheckpointV1(sessionStorage,"old"),null);
    } else if (mode === "successor-foreign" || mode === "successor-refused") {
      assert.equal(output[0],"D");
      assert.equal(output[4],true);
      assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"old"),{base:"A",draft:"D"});
    } else {
      assert.equal(output[0],"D");
      assert.deepEqual(checkpoint.readCheckpointV1(sessionStorage,"old"),{base:candidate?"C":"A",draft:"D"}, "successive acknowledgements");
    }
  }
  await React.act(async () => root.unmount());
}
const failures: string[] = [];
for (const strict of trace ? [false] : [false,true]) for (const mode of trace ? ["batched"] as const : ["triple","revisit","revisit-queued","revisit-foreign","rapid","input-refusal","owner-switch","storage-refusal","batched","successor-foreign","successor-refused","successor-discard"] as const) {
  try { await advanced(strict,mode); } catch (error) { failures.push(String({strict,mode}) + ": " + String(error)); }
}
if (failures.length) { console.error(failures.join("\n")); process.exitCode = 1; }

dom.window.close();
console.log((candidate ? "candidate" : "current") + " real React/jsdom: 20 strict/normal controls, " + (24-failures.length) + "/24 lifecycle stress controls passed");
