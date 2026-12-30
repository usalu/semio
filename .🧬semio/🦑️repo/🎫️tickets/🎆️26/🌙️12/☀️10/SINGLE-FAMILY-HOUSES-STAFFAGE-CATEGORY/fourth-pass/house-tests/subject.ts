/** 🧪️ Runs the subject of each scenario of the staffage test files named on the command line and writes `{ test: { scenario: projection } }`: `bun subject.ts <out.json> <tests folder> <test>…`. */
import { writeFileSync } from "node:fs";
const [out, folder, ...tests] = process.argv.slice(2);
const results: Record<string, Record<string, unknown>> = {};
for (const test of tests) {
  const adapter = (await import(`${folder}/${test}/🟦️.ts`)).default as { scenarios: Record<string, { subject?: (context: unknown) => unknown }> };
  results[test] = {};
  for (const [id, { subject }] of Object.entries(adapter.scenarios)) if (subject) results[test]![id] = ((await subject({})) as { projection: unknown }).projection;
}
writeFileSync(out!, JSON.stringify(results));
