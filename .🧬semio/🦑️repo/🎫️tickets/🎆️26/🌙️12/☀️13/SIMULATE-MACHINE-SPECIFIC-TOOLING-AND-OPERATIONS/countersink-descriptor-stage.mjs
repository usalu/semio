import { readFile, writeFile } from "node:fs/promises";

const path = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component/🔣️.json";
let text = await readFile(path, "utf8");
const descriptor = JSON.parse(text);
const old = descriptor.manifest.topicContributions[0].payload.machinesJson;
if (old !== descriptor.contributions.topicContributions[0].payload.machinesJson) throw Error("descriptor catalog copies differ");
const start = old.indexOf('"id":"holeDeburr"');
const end = old.indexOf('],"rules":', start);
if (start < 0 || end < 0) throw Error("hole deburr capability missing");
let section = old.slice(start, end);
const recipe = '"recipe":{"recipe":"pocketCut","diameter":"cutterDiameter","depth":"chamferDepth"}';
if (!section.includes(recipe)) throw Error("unexpected deburr recipe");
section = section.replace(recipe, '"recipe":{"recipe":"countersinkCut","bore":"holeDiameter","cutter":"cutterDiameter","depth":"chamferDepth","angle":"includedAngle"}');
section = section.replace('"parameters":[', '"parameters":[{"id":"holeDiameter","label":{"en":"Hole Diameter","de":"Bohrungsdurchmesser"},"value":0.006,"unit":"length","min":0.001,"max":0.03,"step":0.001},');
section += ',{"id":"includedAngle","label":{"en":"Included Angle","de":"Spitzenwinkel"},"value":1.5707963267948966,"unit":"angle","min":0.1,"max":3.0,"step":0.0087266}';
const next = old.slice(0, start) + section + old.slice(end);
JSON.parse(next);
const before = JSON.stringify(old), after = JSON.stringify(next);
if (text.split(before).length !== 3) throw Error("expected two catalog copies");
text = text.replaceAll(before, after);
const binaryPath = path.replace("🔣️.json", "🛂️.descriptor.semio");
const binary = await readFile(binaryPath), original = Buffer.from(old), index = binary.indexOf(original);
function varint(value) { const result = []; do { const byte = value & 127; value = Math.floor(value / 128); result.push(byte | (value ? 128 : 0)); } while (value); return Buffer.from(result); }
const prefix = varint(original.length);
if (index < 0 || !binary.subarray(index - prefix.length, index).equals(prefix)) throw Error("descriptor string framing differs");
const payload = Buffer.from(next);
await writeFile(path, text);
await writeFile(binaryPath, Buffer.concat([binary.subarray(0, index - prefix.length), varint(payload.length), payload, binary.subarray(index + original.length)]));
