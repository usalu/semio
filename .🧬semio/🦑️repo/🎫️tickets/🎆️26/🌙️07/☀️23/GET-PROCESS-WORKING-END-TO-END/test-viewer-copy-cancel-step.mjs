/** 🧪 Exercise the actual staged Viewer Copy cancellation predicates without a browser. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

const steps = JSON.parse(readFileSync(process.argv[2], "utf8"));
const mark = steps.find(step => step.name === "VC size cancel an admitted Viewer Copy from its progress control");
const retire = steps.find(step => step.name === "VC size cancelled Copy retires without writing");
assert.ok(mark && retire, "missing staged operation cancellation witnesses");
const operate = (fault) => {
  const id = "workpiece/framework.operation.0000000000000007.cancel";
  let callback, visible = false, clicks = 0;
  const button = {
    id, disabled: false, innerText: "Cancel",
    getAttribute: () => null,
    click: () => { clicks += 1; if (fault !== "not-retired") visible = false; },
  };
  const doc = {
    body: {},
    querySelectorAll: () => visible ? [button] : [],
    getElementById: key => visible && key === id ? button : visible && key === id.replace(/cancel$/, "progress") && fault !== "no-progress" ? {} : null,
  };
  const h = {
    click: async label => { assert.equal(label, "Copy"); visible = true; callback(); },
    until: async predicate => { const got = predicate(); assert.ok(got, "condition not observed"); return got; },
    ok: assert.ok, json: JSON.stringify, wait: async () => {},
  };
  const window = { __h: h, __sizeCopyWrites: [] };
  const js = (step) => runInNewContext(step.js, { window, document: doc,
    MutationObserver: class { constructor(cb) { callback = cb; } observe() {} disconnect() {} },
  });
  return { js, writes: window.__sizeCopyWrites, get clicks() { return clicks; } };
};
const actual = operate();
assert.equal(JSON.parse(await actual.js(mark)).id, "workpiece/framework.operation.0000000000000007.cancel");
assert.equal(actual.clicks, 1);
await actual.js(retire);
const neverShown = operate("no-progress");
await assert.rejects(() => neverShown.js(mark));
assert.equal(neverShown.clicks, 0);
const notRetired = operate("not-retired");
await notRetired.js(mark);
await assert.rejects(() => notRetired.js(retire));
actual.writes.push("unexpected");
await assert.rejects(() => actual.js(retire));
console.log("Viewer Copy cancellation witness accepted an exact retired control and rejected missing progress, delayed retirement and a clipboard write");
