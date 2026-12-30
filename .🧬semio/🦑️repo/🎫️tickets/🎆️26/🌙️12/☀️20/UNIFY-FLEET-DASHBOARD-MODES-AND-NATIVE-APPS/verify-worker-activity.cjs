const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.join(__dirname, "../../../../../../..");
const consoleRoot = path.join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🎛️console");
const messages = {en: {}, de: {}};
const html = value => String(value).replace(/[&<>"']/g, char => "&#" + char.charCodeAt(0) + ";");
const used = [];
const context = vm.createContext({
  messages, at:null, t: key => messages.en[key] ?? key, textPair: en => en, lang: "en", escape: html,
  number: String, option: (key, label) => '<option value="' + key + '">' + label + "</option>",
  table: (_, keys, rows) => keys.join(" ") + rows.flat(2).join(" "),
  gridRow: cells => cells, gridCell: cell => cell, cbDate: String, cbDuration: n => n + " ms",
  nodeButton: id => "Machine " + html(id), list: n => Array.isArray(n) ? n : [], render: () => used.push("render"),
});
for (const file of ["workmodel.js", "overview.js"]) {
  vm.runInContext(fs.readFileSync(path.join(consoleRoot, file), "utf8"), context, {filename: file});
}
const run = source => vm.runInContext(source, context);
const now = 1_000_000;
const nodes = [
  {id:"missing",at:now},
  {id:"partial-empty",at:now,activityAtMs:now,activityPartial:true,activity:[]},
  {id:"partial-active",at:now,activityAtMs:now,activityPartial:true,activity:[{kind:"editing",atMs:now}]},
  {id:"quiet",at:now,activityAtMs:now,activity:[]},
  {id:"stale",at:now,activityAtMs:500_000,activityPartial:true,activity:[{kind:"prompt",tool:"expired",atMs:500_000}]},
  {id:"worker",at:now,activityAtMs:now-5000,activity:[{kind:"harness",tool:"old-harness",atMs:now-6000}]},
  {id:"builder",at:now,activityAtMs:now,activity:[{kind:"harness",tool:"copilot",taskId:"check-124",atMs:now}]}
];
const data = {projects:[{id:"@repo/app",name:"App"}],nodes:[{
  id:"worker",at:now,activityAtMs:now,activity:[
    {kind:"prompt",tool:"codex",project:"@repo/app",taskId:"prompt-123",pid:12,source:"prompt-launch",atMs:now,startedAtMs:now-3500,
      email:"someone@example.com",prompt:"private prompt text",content:"private session content"},
    {kind:"prompt",tool:"someone@example.com",taskId:"private prompt text",atMs:now},
  ]
}]};
Object.assign(context, {data, nodesFixture:nodes, now});
const workers = run("cbWorkModel(data,nodesFixture,now)");
assert.equal(workers.find(w=>w.id==="missing").telemetry, "missing");
assert.equal(workers.find(w=>w.id==="quiet").telemetry, "quiet");
assert.equal(workers.find(w=>w.id==="stale").telemetry, "stale");
assert.equal(workers.find(w=>w.id==="partial-empty").telemetry, "partial");
assert.equal(workers.find(w=>w.id==="partial-active").telemetry, "partial");
assert.equal(workers.find(w=>w.id==="partial-active").activities[0].kind, "editing");
assert.equal(run('ovActivity(cbWorkModel(data,nodesFixture,now).find(w=>w.id==="partial-empty"))'), "partial");
const worker = workers.find(w=>w.id==="worker");
assert.equal(worker.telemetry, "live");
assert.equal(worker.telemetryAtMs, now);
assert.equal(worker.activities[0].label, "App");
assert.ok(!JSON.stringify(worker).includes("old-harness"));
assert.ok(!JSON.stringify(workers).includes("someone@example.com"));
assert.ok(!JSON.stringify(workers).includes("private prompt text"));
assert.ok(!JSON.stringify(workers).includes("private session content"));
context.worker = worker;
const detail = run('ovWorkerDetail(worker,now,true)');
for (const text of ["Prompt launched","codex","prompt-123","PID","12","prompt-launch","App","3500 ms"]) assert.ok(detail.includes(text), text);
assert.ok(!detail.includes("old-harness"));

context.workers = workers;
context.filters = {query:"check-124 copilot", status:"harness", telemetry:"live",worker:"builder"};
const filtered = run("ovWorkerTable(workers,now,filters,true)");
assert.ok(filtered.includes("check-124"));
assert.ok(filtered.includes("copilot"));
assert.ok(!filtered.includes("old-harness"));
assert.ok(!filtered.includes("prompt-123"));

const cases = JSON.parse(fs.readFileSync(path.join(consoleRoot, "workmodel-cases.json"), "utf8"));
for (const test of cases) {
  Object.assign(context, {data:test.data,nodesFixture:test.nodes,now:test.now});
  const normalized = run("cbWorkModel(data,nodesFixture,now).map(({telemetry,telemetryAtMs,...row})=>row)");
  assert.deepEqual(JSON.parse(JSON.stringify(normalized)), test.expected, test.name);
}
console.log("Worker activity projection and display passed");
