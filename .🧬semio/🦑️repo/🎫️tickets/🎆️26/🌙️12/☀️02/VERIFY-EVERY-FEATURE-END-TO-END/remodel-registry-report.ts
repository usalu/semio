import { generatePluginRegistryReport } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
const report = generatePluginRegistryReport(process.cwd(), { filterPlaygroundPlugin: "remodel", staleChannel: "exclude" });
const row = report.entries.find(row => row.pluginId === "remodel");
console.log(JSON.stringify({ admitted: !!row, diagnostics: report.diagnostics.filter(row => row.pluginId === "remodel"), entries: report.entries.map(row => row.pluginId) }));
if (!row) process.exitCode = 1;
