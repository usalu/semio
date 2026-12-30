import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import cases from "./🧫️remodel-adoption-cases.json";
import { planAdoptionsAgainstTreeV1 } from "./📜️plan-remodel-adoptions.ts";
import { promoteSiteV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

const schema = { type: "object", additionalProperties: false, required: ["cases"], properties: { cases: { type: "array", items: { type: "object", required: ["name", "path", "current", "candidate", "tree", "expected"], properties: { name: { type: "string" }, path: { type: "string" }, current: { type: ["string", "null"] }, candidate: { type: "string" }, tree: { type: ["string", "null"] }, receipt: { type: "boolean" }, expected: { enum: ["adopt", "unchanged", "refuse"] } }, additionalProperties: false } } } };
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const blob = (text: string) => createHash("sha1").update(`blob ${Buffer.byteLength(text)}\0`).update(text).digest("hex");
const generated = join(import.meta.dir, "🗑️generated");

test("the neutral adoption cases follow the schema and independent digest oracle", async () => {
  expect(new Ajv().validate(schema, cases)).toBe(true);
  await mkdir(generated, { recursive: true });
  for (const row of cases.cases) {
    const root = await mkdtemp(join(generated, "adoption-test-"));
    try {
      if (row.current !== null) { await mkdir(dirname(join(root, row.path)), { recursive: true }); await writeFile(join(root, row.path), row.current); }
      if ("receipt" in row && row.receipt) await writeFile(join(root, ".semio-site.json"), "{}");
      const entries = [{ path: row.path, bytes: Buffer.byteLength(row.candidate), sha256: sha(row.candidate) }];
      const tree = new Map(row.tree === null ? [] : [[row.path, blob(row.tree)]]);
      const run = () => planAdoptionsAgainstTreeV1(root, entries, tree);
      if (row.expected === "refuse") await expect(run()).rejects.toThrow();
      else expect(await run(), row.name).toEqual(row.expected === "adopt" ? [{ path: row.path, sha256: sha(row.current!) }] : []);
    } finally { await rm(root, { recursive: true, force: true }); }
  }
});

test("linked or non-directory path components and duplicate case-folded names are refused", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "adoption-links-"));
  try {
    await symlink(".", join(root, "linked"));
    const row = { path: "linked/file", bytes: 1, sha256: sha("x") };
    await expect(planAdoptionsAgainstTreeV1(root, [row], new Map())).rejects.toThrow("Not a regular site file");
    await expect(planAdoptionsAgainstTreeV1(root, [{ ...row, path: "A" }, { ...row, path: "a" }], new Map())).rejects.toThrow("Duplicate candidate path");
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("the actual promoter accepts only planned collisions and leaves protected and identical files alone", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "adoption-promotion-"));
  const candidate = join(root, "candidate"), destination = join(root, "destination");
  try {
    await mkdir(candidate); await mkdir(destination);
    await writeFile(join(destination, "index.html"), "previous");
    await writeFile(join(destination, "equal.txt"), "same");
    await writeFile(join(destination, "CNAME"), "remodel.example");
    await writeFile(join(candidate, "index.html"), "next");
    await writeFile(join(candidate, "equal.txt"), "same");
    const files = [
      { path: "index.html", bytes: 4, sha256: sha("next") },
      { path: "equal.txt", bytes: 4, sha256: sha("same") },
    ];
    const receipt = JSON.stringify({ version: 1, files });
    await writeFile(join(candidate, ".semio-site.json"), receipt);
    const adopt = await planAdoptionsAgainstTreeV1(destination, files, new Map([["index.html", blob("previous")]]));
    expect(adopt).toEqual([{ path: "index.html", sha256: sha("previous") }]);
    await promoteSiteV1({ candidate, destination, receiptSha256: sha(receipt), adopt });
    expect(await readFile(join(destination, "index.html"), "utf8")).toBe("next");
    expect(await readFile(join(destination, "equal.txt"), "utf8")).toBe("same");
    expect(await readFile(join(destination, "CNAME"), "utf8")).toBe("remodel.example");
    const owned = JSON.parse(await readFile(join(destination, ".semio-site.json"), "utf8"));
    expect(owned.files.map((file: { path: string }) => file.path)).toEqual(["index.html"]);
  } finally { await rm(root, { recursive: true, force: true }); }
});
