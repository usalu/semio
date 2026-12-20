const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const Ajv = require("ajv");

const doctor = path.resolve(process.argv[2]);
const storage = path.join(doctor, "🔎️probes", "💾️storage");
const read = file => JSON.parse(fs.readFileSync(file, "utf8"));
const { cases: rows, volumeCases } = read(path.join(storage, "🧪️tests", "🔣️facts.json"));
const source = fs.readFileSync(path.join(storage, "🦀️.rs"), "utf8");
const protocolFile = source.match(/include_str!\("([^"]+)"\)/)[1];
const protocol = read(path.resolve(storage, protocolFile)).definitions.Protocol.const;
const { PartitionFacts, StorageFacts } = read(path.join(doctor, "🧬️schema", "🔣️.json")).definitions;
const ajv = new Ajv({ strict: true });
const volume = { type: "integer", minimum: 0, maximum: Number.MAX_SAFE_INTEGER };
const validateVolume = ajv.compile({
  type: "object",
  properties: { partition: volume, anchor: volume, root: volume, matches: { type: "boolean" } },
  required: ["partition", "anchor", "root", "matches"],
  additionalProperties: false,
});
for (const scenario of volumeCases) {
  assert(validateVolume(scenario), ajv.errorsText(validateVolume.errors));
  assert.equal(new Set([scenario.partition, scenario.anchor, scenario.root]).size === 1, scenario.matches);
}
const validate = ajv.compile({
  definitions: { PartitionFacts, StorageFacts },
  $ref: "#/definitions/StorageFacts",
});
const sourceRow = source.slice(source.indexOf("fn row("), source.indexOf("#[cfg(test)]"));
assert.deepEqual(Array.from(sourceRow.matchAll(/\.with\("([^"]+)"/g), match => match[1]),
  PartitionFacts.required);

function inspect(file) {
  try {
    return fs.lstatSync(file);
  } catch (error) {
    if (error.code !== "ENOENT" && error.code !== "ENOTDIR") throw error;
    return undefined;
  }
}

const modifiedAt = 1700000000;
const observedAt = modifiedAt * 1000 + 11000;
const scratch = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "doctor-partitions-"));
const partitions = [];
try {
  for (const [index, scenario] of rows.entries()) {
    const root = path.join(scratch, String(index));
    for (const name of scenario.layout) {
      const file = path.join(root, name);
      if (name.endsWith("/")) {
        fs.mkdirSync(file, { recursive: true });
      } else {
        fs.mkdirSync(path.dirname(file), { recursive: true });
        fs.writeFileSync(file, "", { flag: "wx" });
        fs.utimesSync(file, modifiedAt, modifiedAt);
      }
    }

    const imagePath = path.join(root, "fixed.dmg");
    const receiptPath = path.join(root, protocol.receipt);
    if (scenario.imageReceipt) {
      const file = fs.statSync(imagePath);
      const record = { version: 1, dev: file.dev, ino: file.ino, size: file.size };
      if (scenario.imageReceipt === "malformed") record.dev = String(record.dev);
      if (scenario.imageReceipt === "ino") record.ino = file.ino === 0 ? 1 : 0;
      if (scenario.imageReceipt === "size") record.size += 1;
      fs.writeFileSync(receiptPath, JSON.stringify(record));
    }
    const owner = inspect(root);
    const anchor = inspect(path.join(root, protocol.anchor));
    const payload = inspect(path.join(root, protocol.root));
    const receipt = inspect(receiptPath);
    const image = inspect(imagePath);
    let imageState = "published-backing-missing";
    if (image) {
      imageState = "published-backing-unverified";
      if (image.isFile() && receipt?.isFile()) {
        const observed = [1, image.dev, image.ino, image.size];
        const record = read(receiptPath);
        const published = ["version", "dev", "ino", "size"].map(key => record[key]);
        if (image.nlink === 1 && receipt.nlink === 1 && image.dev === owner.dev && receipt.dev === owner.dev
          && published.every((value, index) => value === observed[index])) imageState = "image-backed";
      }
    }
    const directory = owner?.isDirectory() && anchor?.isFile() && payload?.isDirectory()
      && owner.dev === anchor.dev && owner.dev === payload.dev;
    const candidates = [
      ["intent", path.join(root, protocol.swap.intent)],
      ["intent", path.join(root, ".publication", "intent.json")],
      ["receipt", path.join(root, ".publication", "receipt.json")],
    ].map(([kind, marker]) => [kind, inspect(marker)]);
    const marker = candidates.find(([, stat]) => stat?.isFile());
    const observed = {
      id: "products",
      state: directory ? "directory" : receipt?.isFile() && !anchor ? imageState : "absent",
      publication: marker?.[0] ?? "none",
      publicationAgeSeconds: marker ? Math.max(0, Math.floor((observedAt - marker[1].mtimeMs) / 1000)) : null,
    };
    assert.deepEqual(observed, {
      id: "products", state: scenario.state, publication: scenario.publication, publicationAgeSeconds: scenario.age,
    }, scenario.name);
    partitions.push(observed);
  }
  const report = { hostFreeBytes: null, hostTotalBytes: null, partitions };
  assert(validate(report), ajv.errorsText(validate.errors));
  const base = partitions[0];
  for (const invalid of [
    { ...base, state: "mounted" },
    { ...base, publication: "unknown" },
    { ...base, publicationAgeSeconds: -1 },
    { ...base, mounted: false },
  ]) {
    assert(!validate({ ...report, partitions: [invalid] }), JSON.stringify(invalid));
  }
  console.log(`${rows.length} physical partition observations and ${volumeCases.length} volume cases matched under strict Ajv validation and four invalid rows were rejected`);
} finally {
  fs.rmSync(scratch, { recursive: true, force: true });
}
