import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir, mkdtemp, readdir, rm, rmdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import cases from "./pages-cohort.json" with { type: "json" };
import schema from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/📦️publication/📤️export/🧬️schema/🔣️.json" with { type: "json" };
import { exportPlayPagesV1 } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/📦️publication/📤️export/🟦️.ts";
import publication from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/📦️publication/🧬️schema/🔣️.json" with { type: "json" };

const hash = (bytes: string) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const protocol = publication.definitions.Protocol.const;
const validate = new Ajv().compile(schema.definitions.ExportOptions);
const cName = "programming.semio-tech.com\n";
const manifest = JSON.stringify({ version: 1, mode: "release", family: "play", files: [
  { path: "CNAME", bytes: Buffer.byteLength(cName), sha256: hash(cName) },
] });
const cohort = JSON.stringify({ version: 1, mode: "release", pages: [{ family: "play", manifestSha256: hash(manifest) }] });
const actual = hash(cohort);

for (const row of cases.cases) test(`exact cohort export ${row.id}`, async () => {
  const expected = row.modifier === "change" ? hash(cohort + "\n") : row.modifier === "invalid" ? "latest" : actual;
  expect(validate({ cohort: expected }) && actual === expected).toBe(row.accept);
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const dir = await mkdtemp(join(generated, "e-"));
  const root = join(dir, "in");
  const out = join(dir, "out");
  try {
    await Promise.all([mkdir(join(root, "cohort"), { recursive: true }), mkdir(join(root, "play"), { recursive: true })]);
    await Promise.all([
      writeFile(join(root, "cohort", protocol.cohort), cohort),
      writeFile(join(root, "play", protocol.manifest), manifest),
      writeFile(join(root, "play", "CNAME"), cName),
    ]);
    const result = exportPlayPagesV1({ root, out, expected, check: () => {} });
    if (row.accept) {
      expect((await result).cohortSha256).toBe(actual);
    } else {
      await expect(result).rejects.toThrow("Play cohort changed since publication");
      expect(await readdir(dir)).toEqual(["in"]);
    }
  } finally {
    await rm(dir, { recursive: true, force: true });
    await rmdir(generated).catch(error => {
      if (error.code !== "ENOTEMPTY" && error.code !== "ENOENT") throw error;
    });
  }
});
