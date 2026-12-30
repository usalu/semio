import {readFileSync, writeFileSync} from "node:fs";
const root = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const target = `${root}/🧬️schema/📸️snapshot/⚡️model/🔣️.json`;
const design = JSON.parse(readFileSync("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔋️model/🌬️air-system-design/🧬️schema/🔣️.json", "utf8"));
const convert = (value: unknown): unknown => {
  if (Array.isArray(value)) return value.map(convert);
  if (value && typeof value === "object") return Object.fromEntries(Object.entries(value).map(([key, child]) =>
    [key, key === "$ref" && typeof child === "string" && child.startsWith("#/$defs/") ? child.replace("#/$defs/", "#/$defs/AirSystemDesign/$defs/") : convert(child)]));
  return value;
};
delete design.$schema;
const definition = JSON.stringify(convert(design), null, 2).split("\n").map((line, index) => index === 0 ? line : "    " + line).join("\n");
let source = readFileSync(target, "utf8");
if (!source.includes('"air_system_designs"')) {
  source = source.replace('    "air_loops",', '    "air_loops",\n    "air_system_designs",');
  source = source.replace('    "plant_loops": {', '    "air_system_designs": {\n      "type": "array",\n      "items": {\n        "$ref": "#/$defs/AirSystemDesign"\n      }\n    },\n    "plant_loops": {');
  source = source.replace('  "$defs": {', `  "$defs": {\n    "AirSystemDesign": ${definition},`);
  JSON.parse(source);
  writeFileSync(target, source);
}
