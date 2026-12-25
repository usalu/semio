// ⚖️ The TypeScript side of `model-import-differential.py`: converts every case and compares with what Rust answered.
import { readFileSync } from "node:fs";
import { ModelFault, modelGlbStepsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts";

const folder = process.argv[2]!;
const cases = readFileSync(`${folder}/cases.tsv`, "utf8").trimEnd().split("\n");
const expected = readFileSync(`${folder}/rust.txt`, "utf8").trimEnd().split("\n");

function answer(name: string, data: Buffer): string {
  try {
    const steps = modelGlbStepsV1(name, "", new Uint8Array(data), 2 * 1024 * 1024);
    let step = steps.next();
    while (!step.done) step = steps.next();
    return `glb:${Buffer.from(step.value).toString("base64")}`;
  } catch (error) {
    if (!(error instanceof ModelFault)) return `crash:${String(error)}`;
    return error.statement;
  }
}

const ordered = (value: unknown): unknown => (Array.isArray(value) ? value.map(ordered) : typeof value === "object" && value !== null ? Object.fromEntries(Object.entries(value).sort().map(([key, entry]) => [key, ordered(entry)])) : value);

function meaning(line: string): string {
  if (!line.startsWith("glb:")) return line;
  const glb = Buffer.from(line.slice(4), "base64"), length = glb.readUInt32LE(12);
  return JSON.stringify(ordered(JSON.parse(glb.subarray(20, 20 + length).toString()))) + glb.subarray(20 + length + 8).toString("base64");
}

let same = 0, converted = 0;
const differences: string[] = [];
cases.forEach((line, index) => {
  const [name, data] = line.split("\t") as [string, string];
  const mine = answer(name, Buffer.from(data, "base64"));
  if (meaning(mine) === meaning(expected[index]!)) (same++, (converted += mine.startsWith("glb:") ? 1 : 0));
  else differences.push(`${index} ${name}: rust ${expected[index]!.slice(0, 60)} | ts ${mine.slice(0, 60)} | ${JSON.stringify(Buffer.from(data, "base64").toString().slice(0, 200))}`);
});
console.log(`${cases.length} cases, ${same} identical (${converted} of them converted), ${differences.length} different`);
for (const difference of differences.slice(0, 15)) console.log(difference);
process.exit(differences.length === 0 ? 0 : 1);
