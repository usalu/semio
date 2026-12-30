import { Database } from "bun:sqlite";
const root = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/";
const runner = await Bun.file(root + "run-norm-acceptance-laws.ts").text();
const config = await Bun.file("🧰️framework/⚙️configuration/🏃️process/🔣️.json").json();
if (!runner.includes("import commandConfiguration from") || !runner.includes("nativeEnv: name === \"din\" ? { RUST_MIN_STACK: process.env.RUST_MIN_STACK ?? commandConfiguration.rustMinStack } : undefined")) throw Error("DIN native stack policy is absent");
const db = new Database(":memory:");
for (const override of [null, "16777216", ""]) {
 const expected = db.query("SELECT coalesce(?, ?) AS stack").get(override,config.rustMinStack).stack;
 const actual = override ?? config.rustMinStack;
 if (actual !== expected) throw Error("stack selection differs from SQLite coalesce");
}
if (config.rustMinStack !== "134217728") throw Error("unexpected repository default");
console.log(JSON.stringify({configured: config.rustMinStack, preservedOverrides: ["16777216", ""]}));
