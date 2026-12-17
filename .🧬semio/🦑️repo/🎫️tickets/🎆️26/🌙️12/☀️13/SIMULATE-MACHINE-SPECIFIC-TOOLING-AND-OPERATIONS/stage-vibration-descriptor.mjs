import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧩️component";
const jsonPath = join(root, "🔣️.json");
const packPath = join(root, "🛂️.descriptor.semio");
const currentRecipe = { recipe: "boreDrill", radius: "needleRadius", depth: "immersionDepth" };
const curingRecipe = { recipe: "vibrateConcrete", needleRadius: "needleRadius", needleLength: "needleLength", immersionDepth: "immersionDepth", actionRadius: "actionRadius", duration: "vibrationTime" };

function packedLength(length) {
  const bytes = [];
  while (length >= 128) {
    bytes.push((length % 128) + 128);
    length = Math.floor(length / 128);
  }
  return Buffer.from([...bytes, length]);
}

function packedString(value) {
  const bytes = Buffer.from(value);
  return Buffer.concat([packedLength(bytes.length), bytes]);
}

function catalogCopy(descriptor, key) {
  const contribution = descriptor[key].topicContributions.find((entry) => typeof entry.payload?.machinesJson === "string");
  assert(contribution, `missing catalog in ${key}`);
  return contribution.payload.machinesJson;
}

function readPackedStrings(buffer) {
  let at = 0;
  const readLength = () => {
    let length = 0;
    for (let multiplier = 1; multiplier <= 128 ** 4; multiplier *= 128) {
      assert(at < buffer.length);
      const byte = buffer[at++];
      length += (byte % 128) * multiplier;
      if (byte < 128) return length;
    }
    throw new Error("descriptor length exceeds the decoder limit");
  };
  const count = readLength();
  const values = [];
  for (let index = 0; index < count; index += 1) {
    const length = readLength();
    assert(at + length <= buffer.length);
    values.push(buffer.subarray(at, at + length).toString("utf8"));
    at += length;
  }
  return { values, body: buffer.subarray(at) };
}

const apply = process.argv[2] === "--apply";
assert(process.argv.length === 2 || (apply && process.argv.length === 3));
const [currentText, currentPack] = await Promise.all([readFile(jsonPath, "utf8"), readFile(packPath)]);
const descriptor = JSON.parse(currentText);
const source = catalogCopy(descriptor, "contributions");
assert.equal(catalogCopy(descriptor, "manifest"), source);
const machines = JSON.parse(source);
const machine = machines.find((candidate) => candidate.id === "pokerVibrator");
const capability = machine?.capabilities.find((candidate) => candidate.id === "vibrate");
assert(capability, "missing poker vibrator capability");
const installed = JSON.stringify(capability.recipe) === JSON.stringify(curingRecipe);
if (!installed) assert.deepEqual(capability.recipe, currentRecipe);
const parameters = new Map(capability.parameters.map(({ id, unit }) => [id, unit]));
for (const id of [curingRecipe.needleRadius, curingRecipe.needleLength, curingRecipe.immersionDepth, curingRecipe.actionRadius]) assert.equal(parameters.get(id), "length");
assert.equal(parameters.get(curingRecipe.duration), "duration");

const currentStrings = readPackedStrings(currentPack);
assert.equal(currentStrings.values.filter((value) => value === source).length, 1);
capability.recipe = curingRecipe;
capability.description = { en: "Immerses the needle and compacts fresh concrete in its region of influence.", de: "Taucht die Flasche ein und verdichtet Frischbeton im Wirkungsbereich." };
capability.parameters = capability.parameters.filter(({ id }) => id !== "insertSpacing");
capability.rules = capability.rules.filter(({ id }) => !["overlap", "overlapRecommended", "formworkDistance"].includes(id));
if (!capability.rules.some(({ id }) => id === "immersionStock")) capability.rules.splice(1, 0, { id: "immersionStock", left: { operand: "stock", quantity: "height" }, comparison: "atLeast", right: { operand: "parameter", id: "immersionDepth" }, factor: 1, margin: 0, severity: "error", message: { en: "The needle would reach through the fresh layer.", de: "Die Flasche würde durch die frische Lage reichen." } });
capability.duration = { setupSeconds: 0, secondsPerCubicMeter: 0 };
const next = JSON.stringify(machines);
if (installed) assert.equal(next, source, "installed vibrator descriptor differs from the intended catalog");
const quoted = JSON.stringify(source);
assert.equal(currentText.split(quoted).length, 3);
const nextText = currentText.replaceAll(quoted, JSON.stringify(next));
const nextDescriptor = JSON.parse(nextText);
assert.equal(catalogCopy(nextDescriptor, "manifest"), next);
assert.equal(catalogCopy(nextDescriptor, "contributions"), next);

const packed = packedString(source);
const at = currentPack.indexOf(packed);
assert(at >= 0);
assert.equal(currentPack.indexOf(packed, at + packed.length), -1);
const nextPack = Buffer.concat([currentPack.subarray(0, at), packedString(next), currentPack.subarray(at + packed.length)]);
const nextStrings = readPackedStrings(nextPack);
assert.deepEqual(nextStrings.values, currentStrings.values.map((value) => value === source ? next : value));
assert.deepEqual(nextStrings.body, currentStrings.body);

if (apply && !installed) {
  assert.equal(await readFile(jsonPath, "utf8"), currentText);
  assert.deepEqual(await readFile(packPath), currentPack);
  await writeFile(packPath, nextPack);
  await writeFile(jsonPath, nextText);
}
console.log(installed ? "Vibration descriptor parity verified" : apply ? "Vibration descriptor copies updated and verified" : "Verified prospective Vibration descriptor copies and binary framing");
