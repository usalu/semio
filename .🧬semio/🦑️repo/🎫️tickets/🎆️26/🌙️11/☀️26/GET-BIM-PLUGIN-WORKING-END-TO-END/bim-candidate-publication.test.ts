import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { projectCandidatePublicationV1 } from "./bim-candidate-publication.mjs";
import { writeCandidate } from "./site/compact-candidate.mjs";
import { sitePromotionReceiptTextV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";

test("projects only sealed metadata for the verified release", async () => {
  const vectors = await Bun.file(join(import.meta.dir, "bim-candidate-publication.vectors.json")).json();
  const generated = resolve(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const temp = await mkdtemp(join(generated, "projection-"));
  const candidate = temp + "-c", output = join(temp, "publication");
  const route = vectors.tree + "🏬️bim/", text = JSON.stringify({ trees: [vectors.tree] });
  const contents = { "index.html": "site", "release.json": text, ...Object.fromEntries(Object.entries(vectors.metadata).map(([name, value]) => [route.slice(1) + name, value])), [route.slice(1) + "component.wasm"]: vectors.binary };
  const files = Object.entries(contents).map(([path, value]) => ({ path, source: Buffer.from(value as string) }));
  const hash = (value: Uint8Array) => createHash("sha256").update(value).digest("hex");
  const rows = files.map(({ path, source }) => ({ path, bytes: source.length, sha256: hash(source) })).sort((a, b) => a.path < b.path ? -1 : 1);
  const seal = Buffer.from(sitePromotionReceiptTextV1(rows)), pin = hash(seal);
  try {
    await writeCandidate(candidate, files, { seal });
    await expect(projectCandidatePublicationV1(candidate, "0".repeat(64), { route, text }, output)).rejects.toThrow();
    await expect(projectCandidatePublicationV1(candidate, pin, { route, text: text + " " }, output)).rejects.toThrow();
    await expect(projectCandidatePublicationV1(candidate, pin, { route: "/wrong/", text }, output)).rejects.toThrow();
    expect(await projectCandidatePublicationV1(candidate, pin, { route, text }, output)).toBe(output);
    expect((await readdir(output)).sort()).toEqual(Object.keys(vectors.metadata).sort());
    for (const [name, value] of Object.entries(vectors.metadata)) expect(await readFile(join(output, name), "utf8")).toBe(value);
    await expect(projectCandidatePublicationV1(candidate, pin, { route, text }, output)).rejects.toThrow();
    const receipt = rows.find(row => row.path === route.slice(1) + "🧾️receipt.json")!;
    await writeFile(join(candidate, "objects", receipt.sha256), "tampered");
    await expect(projectCandidatePublicationV1(candidate, pin, { route, text }, join(temp, "tampered"))).rejects.toThrow();
  } finally {
    await rm(temp, { recursive: true, force: true });
    await rm(candidate, { recursive: true, force: true });
  }
});
