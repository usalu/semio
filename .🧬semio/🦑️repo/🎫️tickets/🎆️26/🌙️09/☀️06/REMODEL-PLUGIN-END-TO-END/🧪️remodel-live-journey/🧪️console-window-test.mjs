import assert from "node:assert/strict";
import { fatalConsoleSince } from "./📜️console-window.mjs";
const rows = [{kind:"error",text:"export cancelled"}, {kind:"warning",text:"ordinary warning"}, {kind:"pageerror",text:"new failure"}];
assert.deepEqual(fatalConsoleSince(rows, 0, ["trap"]).map(row => row.text), ["export cancelled", "new failure"]);
assert.deepEqual(fatalConsoleSince(rows, 1, ["trap"]).map(row => row.text), ["new failure"]);
assert.deepEqual(fatalConsoleSince(rows, 2, ["trap"]).map(row => row.text), ["new failure"]);
assert.deepEqual(fatalConsoleSince(rows, 3, ["trap"]), []);
assert.equal(fatalConsoleSince([{kind:"warning",text:"guest trap"}], 0, ["trap"]).length, 1);
