import { readFileSync } from "node:fs";
const cases = JSON.parse(readFileSync(new URL("../../../🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-browser-cases.json", import.meta.url), "utf8"));
const { exampleLabels } = await import("../../../🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END/wfc-browser-scenario.ts");
for (const row of cases.variants) for (const locale of ["en", "de"] as const) console.log(row.variant, locale, JSON.stringify(exampleLabels(row, locale).map((example: { label: string }) => example.label)));
