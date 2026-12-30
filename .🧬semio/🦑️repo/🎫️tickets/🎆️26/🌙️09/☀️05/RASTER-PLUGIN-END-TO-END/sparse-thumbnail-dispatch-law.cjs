const fs = require("node:fs"), path = require("node:path");
const { Gate } = require("./sparse-thumbnail-dispatch-model.cjs");
const fixture = JSON.parse(fs.readFileSync(path.join(__dirname, "sparse-thumbnail-dispatch.json"), "utf8"));
let assertions = 0;
for (const test of fixture.cases) {
  const gate = new Gate(), tickets = new Map(), saved = new Map(), actual = [];
  for (const step of test.steps) {
    const [op, scope, paid] = step.split(":");
    let value;
    if (op === "visit") value = gate.visit(scope);
    else if (op === "effect") { const ticket = gate.effect(scope); value = ticket === undefined ? "none" : `effect:${ticket}`; if (ticket !== undefined) tickets.set(scope, ticket); }
    else if (op === "admit") value = gate.admit(tickets.get(scope), scope);
    else if (op === "save") { saved.set(scope, tickets.get(scope)); value = "saved"; }
    else if (op === "admit-saved") value = gate.admit(saved.get(scope), scope);
    else if (op === "complete") value = gate.complete(tickets.get(scope), scope);
    else if (op === "cancel") value = gate.cancel(tickets.get(scope));
    else if (op === "retire") value = gate.retire(tickets.get(scope), scope, paid === "yes");
    else throw new Error(`unknown operation ${op}`);
    actual.push(value);
  }
  if (JSON.stringify(actual) !== JSON.stringify(test.events)) throw new Error(`${test.id}: ${JSON.stringify(actual)}`);
  assertions += actual.length;
}
console.log(`${assertions} deferred thumbnail dispatch assertions passed`);
