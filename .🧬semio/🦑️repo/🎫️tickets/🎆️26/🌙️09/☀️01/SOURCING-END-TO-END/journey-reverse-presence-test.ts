import { strict as assert } from "node:assert";
import { readFile } from "node:fs/promises";

const source = await readFile(new URL("./journey-collaboration.ts", import.meta.url), "utf8");
const body = source.match(/await a\.step\("presence: user2's selection and hover mark the row for user1", async \(\) => \{([\s\S]*?)\n    \}\);/u)?.[1];
assert.ok(body, "reverse presence step exists");
const AsyncFunction = Object.getPrototypeOf(async () => {}).constructor;
const step = new AsyncFunction("assert", "rowIn", "a", "b", "second", "marked", body);
for (const [hover, selection, pass] of [[true, true, true], [false, true, false], [true, false, false]] as const) {
  const actions: string[] = [];
  const a = { eventually: (check: () => Promise<void>) => check() };
  const b = { pool: () => ({}) };
  const rowIn = () => ({ hover: async () => { actions.push("hover"); }, click: async () => { actions.push("click"); } });
  const marked = async () => ({ marks: [hover && actions.includes("hover") ? "hover" : "", selection && actions.includes("click") ? "selection:peer" : ""].join(" ") });
  const run = () => step(assert, rowIn, a, b, "row", marked);
  if (pass) { await run(); assert.deepEqual(actions, ["hover", "click"]); }
  else await assert.rejects(run);
}
console.log("Passed reverse presence positive and negative cases");
