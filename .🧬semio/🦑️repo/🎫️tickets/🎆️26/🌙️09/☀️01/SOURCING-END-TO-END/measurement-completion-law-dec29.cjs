const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const _ = require("lodash");
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, "measurement-completion-law-dec29.json"), "utf8"));
function makeOwner(definition, givens) {
  let phase = "running", result;
  return {
    turn(d, g, paid, event) {
      if (d !== definition || g !== givens || phase === "closed") throw Error("source");
      if (!paid) return "pending";
      if (event === "cancel") { phase = "closed"; return "cancelled"; }
      if (phase !== "running") throw Error("finished");
      if (!event.done) return "progress";
      result = event.envelope && !event.limit ? {size:event.bounds && event.bounds[0].map((n,i)=>event.bounds[1][i]-n),volume:event.volume,mass:event.mass} : null;
      phase = "complete"; return "complete";
    },
    read(d,g,paid) {
      if (d !== definition || g !== givens || phase !== "complete") throw Error("source or incomplete");
      return paid ? result : "pending";
    }
  };
}
for (const c of cases) {
  const d = {}, g = {}, owner = makeOwner(d,g);
  assert.equal(owner.turn(d,g,false,c), "pending");
  assert.throws(()=>owner.read(d,g,true));
  assert.throws(()=>owner.turn({},g,true,c));
  assert.equal(owner.turn(d,g,true,c), c.done ? "complete" : "progress");
  if (c.done) { assert.equal(owner.read(d,g,false), "pending"); assert.ok(_.isEqual(owner.read(d,g,true), c.expected)); assert.throws(()=>owner.read(d,{},true)); }
}
const d={},g={},o=makeOwner(d,g); assert.equal(o.turn(d,g,true,"cancel"),"cancelled"); assert.throws(()=>o.read(d,g,true));
console.log(`completion law: ${cases.length} cases and cancellation passed`);
