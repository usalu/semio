import { readFileSync } from "node:fs";
import Ajv from "ajv";

const schema = JSON.parse(readFileSync(new URL("./hold-contract.schema.json", import.meta.url), "utf8"));
const fixture = JSON.parse(readFileSync(new URL("./hold-contract.cases.json", import.meta.url), "utf8"));
const validate = new Ajv({ allErrors: true }).compile(schema);
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
for (const mutate of [value => { value.version = 2; }, value => { delete value.cases[0].actions[1].value; }, value => { value.cases[0].unexpected = true; }]) {
  const invalid = structuredClone(fixture);
  mutate(invalid);
  if (validate(invalid)) throw Error("Malformed fixture was accepted");
}
const results = [];
for (const test of fixture.cases) {
  const state = structuredClone(test.initial);
  for (const action of test.actions) {
    switch (action.op) {
      case "hold": state.hold = true; break;
      case "release": state.hold = false; break;
      case "restart": break;
      case "rebaseline-done": state.rebaseline = false; break;
      case "receive": state.files[action.path] = action.value; break;
      default: {
        const event = { kind: action.op, path: action.path, ...(action.op === "delete" ? {} : { value: action.value }) };
        if (action.op === "put") state.files[action.path] = action.value;
        if (action.op === "delete") delete state.files[action.path];
        (state.hold ? state.pending : state.events).push(event);
      }
    }
  }
  if (JSON.stringify(state) !== JSON.stringify(test.expected)) throw Error(`Synthetic case failed: ${test.id}`);
  results.push({ id: test.id, hold: state.hold, pending: state.pending.length, events: state.events.length });
}
console.log(JSON.stringify({ model: "synthetic", results }));
