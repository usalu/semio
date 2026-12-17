import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const root = "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧩️component";
const jsonPath = join(root, "🔣️.json");
const packPath = join(root, "🛂️.descriptor.semio");
const currentRecipe = { recipe: "bladeCut", kerf: "shearGap", length: "bladeLength", depth: "maxThickness" };
const curingRecipe = { recipe: "shearSheet", gap: "shearGap", length: "bladeLength", maxThickness: "maxThickness", rake: "rakeAngle" };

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
const machine = machines.find((candidate) => candidate.id === "guillotineShear");
const capability = machine?.capabilities.find((candidate) => candidate.id === "shear");
assert(capability, "missing guillotine shear capability");
const installed = JSON.stringify(capability.recipe) === JSON.stringify(curingRecipe);
if (!installed) assert.deepEqual(capability.recipe, currentRecipe);
const parameters = new Map(capability.parameters.map(({ id, unit }) => [id, unit]));
for (const id of [curingRecipe.gap, curingRecipe.length, curingRecipe.maxThickness]) assert.equal(parameters.get(id), "length");

const currentStrings = readPackedStrings(currentPack);
assert.equal(currentStrings.values.filter((value) => value === source).length, 1);
capability.recipe = curingRecipe;
if (!capability.parameters.some(({ id }) => id === "rakeAngle")) capability.parameters.push({ id: "rakeAngle", label: { en: "Blade Rake", de: "Messerneigung" }, value: 0.03490658503988659, unit: "angle", min: 0, max: 0.08726646259971647, step: 0.008726646259971648 });
capability.duration = { setupSeconds: 40, secondsPerCubicMeter: 0 };
const next = JSON.stringify(machines);
if (installed) assert.equal(next, source, "installed shear descriptor differs from the intended catalog");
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
console.log(installed ? "Shear descriptor parity verified" : apply ? "Shear descriptor copies updated and verified" : "Verified prospective Shear descriptor copies and binary framing");
