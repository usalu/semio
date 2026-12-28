import { expect, mock } from "bun:test";

const cases: { name: string; run: () => void | Promise<void> }[] = [];
const register = (name: string, run: () => void | Promise<void>) => { cases.push({ name, run }); };
const describe = (_name: string, declare: () => void) => declare();
mock.module("vitest", () => ({ expect, it: register, describe }));
const suite = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🧪️tests/🔍️plugin-module-resolution/🟦️.ts", import.meta.url);
await import(suite.href);
if (!cases.length) throw new Error("No authored hub resolution tests registered");
for (const { name, run } of cases) {
  await run();
  console.log("Passed: " + name);
}
console.log(cases.length + " authored hub resolution test bodies passed");
