/** 🩺 Validate current g1-m12 readiness bytes without the failing installed reader. */
const { readFileSync, openSync, closeSync, readSync, fstatSync, constants } = require("node:fs");
const { createHash } = require("node:crypto");
const Ajv = require("ajv");

const path = "/Volumes/semio-store/v1/origins/g1-m12/ready.json";
const schemaPath = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json";
const schema = JSON.parse(readFileSync(schemaPath, "utf8"));
const maximum = schema.definitions.WorkerReadPolicy.const.maximumStatusBytes;
const raw = Buffer.alloc(maximum + 1);
const fd = openSync(path, constants.O_RDONLY | constants.O_NOFOLLOW);
let result;
try {
  const prior = fstatSync(fd);
  if (!prior.isFile() || prior.size > maximum) throw Error("unusable readiness record");
  let length = 0;
  let received;
  while (length < raw.length && (received = readSync(fd, raw, length, raw.length - length, null)) > 0) length += received;
  const after = fstatSync(fd);
  for (const name of ["dev", "ino", "size", "mtimeMs", "ctimeMs"]) {
    if (prior[name] !== after[name]) throw Error("readiness record changed while reading");
  }
  if (length !== after.size || length > maximum) throw Error("readiness bytes outside limit");
  result = raw.subarray(0, length);
} finally {
  closeSync(fd);
}

const row = JSON.parse(result.toString("utf8"));
const validate = new Ajv({ allErrors: true, strict: false }).compile({ ...schema, $ref: "#/definitions/Status" });
console.log(JSON.stringify({
  sha256: createHash("sha256").update(result).digest("hex"),
  ageSeconds: Math.floor((Date.now() - row.updatedMs) / 1000),
  ready: row.ready,
  stage: row.stage,
  refusal: row.refusal?.code,
  generation: row.generation,
  matchesCurrentStatusSchema: validate(row),
  schemaErrors: validate.errors?.slice(0, 8).map(x => ({ keyword: x.keyword, path: x.instancePath }))
}));
