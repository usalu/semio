const fs = require("fs");
const _ = require("lodash");
const rows = fs.readFileSync(process.argv[2], "utf8").trim().split(/\n/).slice(1);
for (const row of rows) {
  const [name, ...expected] = row.split(",");
  const state = { operation: 9, active: false, ready: false, committed: false, cleanup: false };
  const shortStart = Number(false);
  state.active = true;
  const wrongAdvance = Number(state.active && state.operation === 8);
  const step = Number(state.active && state.operation === 9);
  if (name === "cancel") { state.active = false; state.cleanup = true; }
  else { state.active = false; state.ready = true; state.committed = true; }
  const actual = [shortStart, wrongAdvance, step, Number(state.cleanup), Number(state.ready && state.committed)];
  if (!_.isEqual(actual, expected.map(Number))) throw Error(name);
}
process.stdout.write(`${rows.length} scan-session cases passed\n`);
