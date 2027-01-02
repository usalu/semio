import { expect, test } from "bun:test";
import { mkdtemp, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import fixture from "./raster-proof-fixture.json" with { type: "json" };
import { sha256 } from "@noble/hashes/sha2.js";
import { bytesToHex } from "@noble/hashes/utils.js";
import { copyRasterPromotionV1, retainRasterProof, verifyRasterProofFiles } from "./raster-proof-retention.ts";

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

test("copies the exact packed promotion file without copying its internal receipt", async () => {
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "promotion-test-"));
  const source = join(root, "source"), output = join(root, "output");
  const { page, contents, changed } = fixture.promotion;
  const digest = (data: string) => bytesToHex(sha256(new TextEncoder().encode(data)));
  try {
    await mkdir(source);
    await writeFile(join(source, page), contents);
    const manifest = JSON.stringify({ version: 1, files: [{ path: page, bytes: Buffer.byteLength(contents), sha256: digest(contents) }] });
    await writeFile(join(source, ".semio-site.json"), manifest);
    await copyRasterPromotionV1(source, output, digest(manifest));
    expect(await readdir(output)).toEqual([page]);
    expect(digest(await readFile(join(output, page), "utf8"))).toBe(digest(contents));
    await expect(copyRasterPromotionV1(source, join(root, "other"), "0".repeat(64))).rejects.toThrow("receipt digest");
    await writeFile(join(source, page), changed);
    await expect(copyRasterPromotionV1(source, join(root, "other"), digest(manifest))).rejects.toThrow("file digest changed");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
