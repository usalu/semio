import { expect, mock } from "bun:test";
const cases: { name: string; run: () => void | Promise<void> }[] = [];
const register = (name: string, run: () => void | Promise<void>) => { cases.push({ name, run }); };
mock.module("vitest", () => ({ expect, it: register, describe: (_name: string, declare: () => void) => declare() }));
await import(new URL("../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🎛️activation-manifests/🟦️.ts", import.meta.url).href);
await import(new URL("../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🧩️package-components/🧪️tests/🟦️.ts", import.meta.url).href);
await import(new URL("../../../../../../../🧰️framework/🔨️modules/🎠️kernel/🧪️tests/📦️package-assets/🟦️.ts", import.meta.url).href);
if (!cases.length) throw new Error("No authored activation manifest tests registered");
for (const { name, run } of cases) { await run(); console.log("Passed: " + name); }
console.log(cases.length + " authored activation manifest test bodies passed");
