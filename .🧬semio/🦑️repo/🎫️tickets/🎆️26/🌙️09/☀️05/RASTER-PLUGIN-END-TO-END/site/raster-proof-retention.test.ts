import { expect, test } from "bun:test";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./raster-proof-fixture.json" with { type: "json" };
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { retainRasterProof, verifyRasterProofFiles } from "./raster-proof-retention.ts";

const generated = fileURLToPath(new URL("../🗑️generated/", import.meta.url));

test("retains candidate without overwriting existing files and cleans failed attempts", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "proof-test-"));
  try {
    const candidate = join(root, "candidate");
    await mkdir(candidate);
    await writeFile(join(candidate, fixture.candidateFile), fixture.candidateContent);
    const proof = await retainRasterProof(candidate, root, "passed");
    expect(await readFile(join(proof, fixture.candidateFile), "utf8")).toBe(fixture.candidateContent);
    expect(await readFile(join(proof, "..", fixture.proofFile), "utf8")).toContain(fixture.proofContains);
    await writeFile(join(root, fixture.proofFile), fixture.existingContent);
    const before = (await readdir(root)).sort();
    await expect(retainRasterProof(candidate, root, "passed")).rejects.toThrow();
    expect(await readFile(join(root, fixture.proofFile), "utf8")).toBe(fixture.existingContent);
    expect((await readdir(root)).sort()).toEqual(before);
    expect(await readFile(join(proof, fixture.candidateFile), "utf8")).toBe(fixture.candidateContent);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("failed smoke is retained as a failure with its inputs intact", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "proof-test-"));
  try {
    const candidate = join(root, "candidate");
    await mkdir(candidate);
    await writeFile(join(candidate, fixture.candidateFile), fixture.candidateContent);
    const proof = await retainRasterProof(candidate, root, "failed");
    expect(await readFile(join(proof, fixture.candidateFile), "utf8")).toBe(fixture.candidateContent);
    expect(await readFile(join(proof, "..", fixture.proofFile), "utf8")).toBe(fixture.failedProof);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("retained browser files must match the independent distribution digest before publication", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "proof-test-"));
  try {
    const candidate = join(root, "candidate");
    await mkdir(candidate);
    await mkdir(join(candidate, "assets"));
    const index = join(candidate, fixture.candidateFile);
    await writeFile(index, fixture.candidateContent);
    await writeFile(join(candidate, "assets", "entry.js"), fixture.entryContent);
    const rows = [[fixture.candidateFile, fixture.candidateContent], ["assets/entry.js", fixture.entryContent]].map(([path, text]) => {
      const bytes = new TextEncoder().encode(text);
      return { path, bytes: bytes.length, sha256: bytesToHex(sha256(bytes)) };
    });
    const receipt = { version: 1 as const, host: "fixture.example", files: rows };
    for (const [path, content] of [["CNAME", "fixture.example"], ["README.md", "Example"], [".static-site.json", JSON.stringify(receipt)]])
      await writeFile(join(candidate, path), content);
    const proof = await retainRasterProof(candidate, root, "passed");
    const verify = () => verifyRasterProofFiles(proof, receipt);
    await expect(verify()).resolves.toBeUndefined();
    const servedIndex = join(proof, fixture.candidateFile);
    await writeFile(servedIndex, fixture.candidateContent.toUpperCase());
    await expect(verify()).rejects.toThrow(fixture.candidateFile);
    await writeFile(servedIndex, fixture.candidateContent);
    await writeFile(join(proof, "assets", "extra.js"), fixture.entryContent);
    await expect(verify()).rejects.toThrow("assets/extra.js");
    await rm(join(proof, "assets"), { recursive: true });
    await expect(verify()).rejects.toThrow("assets/entry.js");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
