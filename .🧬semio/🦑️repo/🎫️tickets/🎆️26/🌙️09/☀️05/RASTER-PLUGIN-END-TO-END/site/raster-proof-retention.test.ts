import { expect, test } from "bun:test";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./raster-proof-fixture.json" with { type: "json" };
import { retainRasterProof } from "./raster-proof-retention.ts";

const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));

test("retains candidate without overwriting existing files and cleans failed attempts", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "proof-test-"));
  try {
    const candidate = join(root, "candidate");
    await mkdir(candidate);
    await writeFile(join(candidate, fixture.candidateFile), fixture.candidateContent);
    const proof = await retainRasterProof(candidate, root);
    expect(await readFile(join(proof, fixture.candidateFile), "utf8")).toBe(fixture.candidateContent);
    expect(await readFile(join(proof, "..", fixture.proofFile), "utf8")).toContain(fixture.proofContains);
    await writeFile(join(root, fixture.proofFile), fixture.existingContent);
    const before = (await readdir(root)).sort();
    await expect(retainRasterProof(candidate, root)).rejects.toThrow();
    expect(await readFile(join(root, fixture.proofFile), "utf8")).toBe(fixture.existingContent);
    expect((await readdir(root)).sort()).toEqual(before);
    expect(await readFile(join(proof, fixture.candidateFile), "utf8")).toBe(fixture.candidateContent);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
