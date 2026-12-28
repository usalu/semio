import { expect, mock } from "bun:test";

const cases: { name: string; run: () => void | Promise<void> }[] = [];
const register = (name: string, run: () => void | Promise<void>) => { cases.push({ name, run }); };
const describe = (_name: string, declare: () => void) => declare();
mock.module("bun:test", () => ({ expect, test: register, it: register, describe }));
mock.module("vitest", () => ({ expect, it: register, describe }));

const lifecycle = new URL("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/", import.meta.url);
for (const suite of ["group-plan", "group-steps", "group-entries", "candidate-dependencies"]) {
  const prior = cases.length;
  await import(new URL(suite + ".test.ts", lifecycle).href);
  if (cases.length === prior) throw new Error("No authored tests registered from " + suite);
}
for (const { name, run } of cases) {
  await run();
  console.log("Passed: " + name);
}
console.log(cases.length + " authored test bodies passed");
