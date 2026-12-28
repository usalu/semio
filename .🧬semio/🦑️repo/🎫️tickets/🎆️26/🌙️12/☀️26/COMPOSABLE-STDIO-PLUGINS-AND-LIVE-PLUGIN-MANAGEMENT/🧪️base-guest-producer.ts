import { expect, mock } from "bun:test";
import { mkdirSync } from "node:fs";
const cases: [string, () => unknown][] = [];
mock.module("bun:test", () => ({ expect, test: (name: string, run: () => unknown) => cases.push([name, run]) }));
const output = new URL("./🗑️generated/producer/", import.meta.url).pathname;
mkdirSync(output, { recursive: true });
process.env.SEMIO_TEST_ARTIFACT_DIR = output;
await import("/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🧪️tests/🧱️production-preparation/🟦️.ts");
let failures = 0;
for (const [name, run] of cases) { try { await run(); console.log("PASS " + name); } catch (error) { failures++; console.error("FAIL " + name, error); } }
if (failures) process.exitCode = 1;
