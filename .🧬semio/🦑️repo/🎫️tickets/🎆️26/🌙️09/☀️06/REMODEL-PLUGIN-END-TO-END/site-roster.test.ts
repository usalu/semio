import { test, expect } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { publishSiteV1, listBuildOutputV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/🔣️.json" with { type: "json" };
const root = join(import.meta.dir, "🗑️generated");
test("publisher stages precisely the admitted roster and excludes the artifact receipt", async () => {
  await mkdir(root, { recursive: true }); const dir = await mkdtemp(join(root, "site-roster-")), build = join(dir, "build"), assets = join(dir, "assets"), scratch = join(dir, "scratch");
  try {
    await Promise.all([mkdir(build), mkdir(assets), mkdir(scratch)]);
    for (const [path, content] of Object.entries(fixture.build)) { await mkdir(dirname(join(build, path)), { recursive: true }); await writeFile(join(build, path), content); }
    for (const path of fixture.pictures) { await mkdir(dirname(join(assets, path)), { recursive: true }); await writeFile(join(assets, path), "<svg/>"); }
    const roster = Object.keys(fixture.build).sort(), destination = join(dir, "candidate"), owner = "fixture:site";
    await writeFile(join(build, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files: roster }));
    await publishSiteV1({ buildOutput: build, siteRoot: assets, site: fixture.site, destination, sourceFiles: roster, sourceArtifactOwner: owner, stagingRoot: scratch, pack: listBuildOutputV1 } as never);
    const manifest = JSON.parse(await readFile(join(destination, ".semio-site.json"), "utf8"));
    expect(manifest.files.some((x: {path:string}) => x.path === ".semio-artifact.json")).toBe(false);
    await expect(publishSiteV1({ buildOutput: build, siteRoot: assets, site: fixture.site, destination: join(dir, "bad"), sourceFiles: ["../escape"], sourceArtifactOwner: owner, stagingRoot: scratch, pack: listBuildOutputV1 } as never)).rejects.toThrow();
    await expect(publishSiteV1({ buildOutput: build, siteRoot: assets, site: fixture.site, destination: join(dir, "missing"), sourceFiles: [...roster, "missing.js"], sourceArtifactOwner: owner, stagingRoot: scratch, pack: listBuildOutputV1 } as never)).rejects.toThrow();
    await expect(publishSiteV1({ buildOutput: build, siteRoot: assets, site: fixture.site, destination: join(dir, "receipt"), sourceFiles: [...roster, ".semio-artifact.json"], sourceArtifactOwner: owner, stagingRoot: scratch, pack: listBuildOutputV1 } as never)).rejects.toThrow();
    const abort = new AbortController(); abort.abort();
    await expect(publishSiteV1({ buildOutput: build, siteRoot: assets, site: fixture.site, destination: join(dir, "cancelled"), sourceFiles: roster, sourceArtifactOwner: owner, stagingRoot: scratch, signal: abort.signal, pack: listBuildOutputV1 } as never)).rejects.toThrow();
  } finally { await rm(dir, { recursive: true, force: true }); }
});

test("candidate refuses a copied or fabricated scratch authority", async () => {
  const { withLocalBundleSiteCandidateV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📥️candidate/🟦️.ts");
  await expect(withLocalBundleSiteCandidateV1({ workspace: process.cwd(), variant: "remodel", contribution: "✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🧬️schema/🔣️.json", invocation: {} as never, scratch: {} as never }, async () => "wrong")).rejects.toThrow();
});
