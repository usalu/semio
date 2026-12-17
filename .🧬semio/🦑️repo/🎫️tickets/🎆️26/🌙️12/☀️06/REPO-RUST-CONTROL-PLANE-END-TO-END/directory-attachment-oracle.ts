import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, lstatSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, resolve } from "node:path";

const [observer, author, ticket] = process.argv.slice(2);
const require = createRequire(resolve("package.json"));
const Ajv = require("ajv");
const ajv = new Ajv({ strict: false });
const read = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const fixtures = join(observer, "📋️observation/🧪️tests");
const corpus = read(join(fixtures, "🧫️fixtures/🔣️.json"));
const validCorpus = ajv.compile(read(join(fixtures, "🧬️schema/🔣️.json")));
assert(validCorpus(corpus), JSON.stringify(validCorpus.errors));
const { definitions } = read(join(author, "🧬️schema/🔣️.json"));
const validAnchor = ajv.compile({ ...definitions.Anchor, definitions: { Identity: definitions.Identity } });
const target = join(ticket, "🗑️generated");
const home = mkdtempSync(join(target, "da-"));
const cases = new Set(["attached", "case-fold-anchor", "wrong-case-fold", "fold-anchor-wrong-device", "fold-anchor-replaced"]);
const identity = (path: string) => {
  const stat = lstatSync(path);
  return { dev: String(stat.dev), ino: String(stat.ino), mode: stat.mode };
};

try {
  const rows = corpus.rows.filter((row: { case: string }) => cases.has(row.case));
  assert.equal(rows.length, cases.size);
  for (const [index, row] of rows.entries()) {
    const directory = join(home, String(index));
    const root = join(directory, "m");
    const placeholder = join(directory, "v");
    const anchor = join(directory, "fixed.dir");
    const receipt = join(directory, "image.json");
    mkdirSync(root, { recursive: true });
    mkdirSync(placeholder);
    const underlying = identity(placeholder);
    const { filesystemBytes, maximumPhysicalBytes } = corpus;
    const value = { version: 1, kind: "directory-partition", filesystemBytes, maximumPhysicalBytes, underlying };
    const mode = row.case === "wrong-case-fold" ? "sensitive" : "insensitive";
    const folding = row.case === "attached" ? value : { ...value, caseFold: mode };
    const initiallySensitive = row.case === "fold-anchor-replaced";
    writeFileSync(anchor, JSON.stringify(initiallySensitive ? value : folding) + "\n");
    const initial = lstatSync(anchor);
    writeFileSync(receipt, JSON.stringify({
      dev: initial.dev + Number(row.case === "fold-anchor-wrong-device"),
      ino: initial.ino, size: initial.size, mountDirectory: underlying,
    }));
    if (initiallySensitive) writeFileSync(anchor, JSON.stringify(folding) + "\n");
    const current = lstatSync(anchor);
    const receiptValue = read(receipt);
    const mapped = identity(root);
    const currentAnchor = read(anchor);
    assert.equal(mapped.dev, underlying.dev);
    assert.equal(String(current.dev), mapped.dev);
    assert.notEqual(mapped.ino, underlying.ino);
    let observed = "current";
    if (initiallySensitive) {
      if (initial.size !== current.size) observed = "changed";
    } else if (!validAnchor(currentAnchor) ||
      current.dev !== receiptValue.dev || current.ino !== receiptValue.ino || current.size !== receiptValue.size) {
      observed = "invalid";
    }
    assert.equal(observed, row.expected, row.case);
    console.log(row.case + " " + observed);
  }
} finally {
  rmSync(home, { recursive: true });
}

