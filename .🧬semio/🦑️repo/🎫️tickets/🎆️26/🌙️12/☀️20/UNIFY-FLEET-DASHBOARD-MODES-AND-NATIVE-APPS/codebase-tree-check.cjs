const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const { JSDOM } = require("jsdom");
const { groupBy, orderBy } = require("lodash");

const source = process.argv[2];
const packages = ["desktop", "core", "check"].map((id, i) => ({
  id, name: id, root: ["apps/desktop", "apps/desktop/core", "tools/check"][i], targets: [], workers: [],
}));
const runs = Array.from({ length: 60 }, (_, i) => ({
  id: String(i), kind: "cargo", node: "worker", state: "complete", startedAtMs: i, durationMs: i + 1,
}));
const snapshot = {
  atMs: 1, projects: packages, dag: [],
  builds: { runs, workers: [], artifacts: [], timings: [], health: [] },
  work: { tickets: [], goals: [], blockers: [] },
};

function dashboard(stored) {
  const { window } = new JSDOM('<div id="view"></div><button id="selection-menu"></button>', {
    url: "https://dashboard.example", runScripts: "outside-only",
  });
  if (stored) window.localStorage.setItem("semio.dashboard.codebase.folds", stored);
  window.snapshot = snapshot;
  window.ResizeObserver = class { observe() {} disconnect() {} };
  window.HTMLElement.prototype.scrollIntoView = function () {};
  window.eval(`
    const $ = selector => document.querySelector(selector);
    const messages = {en:{},de:{}}, lang="en", view="codebase", at=null, token="test";
    const t = key => messages[lang][key] || key;
    const textPair = (en,de) => lang==="en"?en:de;
    const number = n => String(n);
    const escape = value => String(value??"").replaceAll("&","&amp;").replaceAll("<","&lt;").replaceAll('"',"&quot;");
    const fragment = new URLSearchParams();
    const list = value => Array.isArray(value)?value:[];
    const option = (value,label,selected=false) => '<option value="'+escape(value)+'" '+(selected?'selected':'')+'>'+escape(label)+'</option>';
    const allNodes = () => [];
    const dgTime = () => "—";
    const dagIndex = () => ({byId:new Map()});
    const heading = () => "";
    const stat = () => "";
    const request = async () => window.snapshot;
    const dgInteracting = false;
    const render = () => { $("#view").innerHTML=codebaseView();mountTables();mountCodebase(); };
    window.CSS = {escape:key=>JSON.stringify(key).slice(1,-1)};
    ${readFileSync(source + "/tables.js", "utf8")}
    ${readFileSync(source + "/overview.js", "utf8")}
    ${readFileSync(source + "/codebase.js", "utf8")}
    cbData=window.snapshot;cb.tab="packages";
    render();
  `);
  return window;
}

const labels = w => [...w.document.querySelectorAll("[data-cb-inspect]")].map(b => b.textContent);
const fold = (w, name) => [...w.document.querySelectorAll("[data-cb-fold]")].find(b => b.getAttribute("aria-label").includes(name));
const initial = dashboard();
assert.deepEqual(labels(initial), packages.map(row => row.name));
fold(initial, "desktop").click();
const [hidden] = groupBy(packages.filter(row => row.root.startsWith("apps/desktop/")), "name").core;
assert.deepEqual(labels(initial), packages.filter(row => row !== hidden).map(row => row.name));
assert.equal(initial.document.activeElement, fold(initial, "desktop"));
assert.equal(fold(initial, "desktop").getAttribute("aria-expanded"), "false");
const reloaded = dashboard(initial.localStorage.getItem("semio.dashboard.codebase.folds"));
assert.deepEqual(labels(reloaded), ["desktop", "check"]);
reloaded.eval('cbGo("packages","core")');
assert.deepEqual(labels(reloaded), ["core"]);
assert.ok(fold(reloaded, "desktop"));
reloaded.document.querySelector("[data-cb-clear]").click();
assert.deepEqual(labels(reloaded), ["desktop", "check"]);

reloaded.document.querySelector('[data-cb-tab="builds"]').click();
reloaded.document.querySelector('[data-sort="cbDuration"]').click();
reloaded.document.querySelector('[data-sort="cbDuration"]').click();
const duration = () => [...reloaded.document.querySelectorAll('tbody [data-column="cbDuration"]')]
  .map(cell => parseInt(cell.textContent, 10)).filter(Number.isFinite);
const expected = orderBy(runs, ["durationMs"], ["desc"]).map(row => row.durationMs);
assert.deepEqual(duration(), expected.slice(0, 50));
reloaded.document.querySelector('[data-cb-page="1"]').click();
assert.ok(fold(reloaded, "worker"));
assert.deepEqual(duration(), expected.slice(50));
const disclosure = fold(reloaded, "worker");
disclosure.focus();
disclosure.dispatchEvent(new reloaded.KeyboardEvent("keydown", { key: "ArrowLeft", bubbles: true }));
assert.deepEqual(labels(reloaded), []);
assert.equal(reloaded.document.activeElement, fold(reloaded, "worker"));
assert.equal(fold(reloaded, "worker").getAttribute("aria-expanded"), "false");
fold(reloaded, "worker").dispatchEvent(new reloaded.KeyboardEvent("keydown", { key: "ArrowRight", bubbles: true }));
assert.deepEqual(duration(), expected.slice(0, 50));
reloaded.eval("refreshCodebase(true)").then(() => {
  assert.equal(reloaded.document.activeElement, fold(reloaded, "worker"));
  console.log("Codebase tree scenarios passed");
}).catch(error => {
  console.error(error);
  process.exitCode = 1;
});
