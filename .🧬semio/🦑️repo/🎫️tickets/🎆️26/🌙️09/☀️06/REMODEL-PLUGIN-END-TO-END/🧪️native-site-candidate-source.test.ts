import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { loadProductFunctionsV1 } from "@semio-tech/process/testing/extracted-function";
import fixture from "./🧫️native-site-candidate-source.json";

const distribution = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
const candidate = join(distribution, "🚚️distribution/🌐️static-site/📥️candidate/🟦️.ts");

test("the native candidate packages the held release declaration and preview images", async () => {
  const parent = join(import.meta.dir, "🗑️generated");
  const dir = await mkdtemp(join(parent, "cut-"));
  const workspace = join(dir, "w"), frozen = join(dir, "f"), scratch = join(dir, "s"), output = join(dir, "v");
  const invocation = {}, control = { signal: new AbortController().signal }, lane = {}, pin = { lane, control };
  const loader = await import(join(distribution, "🧩️contribution/📥️loading/🟦️.ts"));
  const publication = await import(join(distribution, "🌐️site/📤️publication/🟦️.ts"));
  const { distributionFileWitness } = await import(join(distribution, "🚚️distribution/📥️source/🟦️.ts"));
  const writeSite = async (root: string, value: typeof fixture.frozen) => {
    const site = join(root, "site");
    await mkdir(site, { recursive: true });
    const files = {
      "entry.ts": "export {};",
      "config.ts": "export {};",
      "dev.json": JSON.stringify({ ownerRoot: "site", viteConfig: "site/config.ts", browserEntry: "site/entry.ts", site: "site/site.json" }),
      "site.json": JSON.stringify({
        version: 1, title: { en: value.title, de: value.title }, purpose: { en: "Fixture", de: "Fixture" },
        icon: "icon.svg", budgetBytes: 1000000, staticLocalStorage: true,
        editors: [{ variant: "sample", name: { en: "Sample", de: "Sample" }, purpose: { en: "Sample", de: "Sample" }, picture: "picture.svg" }],
      }),
      "icon.svg": value.icon,
      "picture.svg": value.picture,
    };
    await Promise.all(Object.entries(files).map(([name, data]) => writeFile(join(site, name), data)));
  };
  try {
    await Promise.all([writeSite(workspace, fixture.workspace), writeSite(frozen, fixture.frozen), mkdir(scratch), mkdir(output)]);
    const files = ["boot.js", "index.html"];
    await writeFile(join(output, "index.html"), '<!doctype html><html><head><meta charset="utf-8"><title>Semio</title></head><body><div id="root"></div><script type="module" src="/boot.js"></script></body></html>');
    await writeFile(join(output, "boot.js"), "export {};");
    await writeFile(join(output, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: "fixture:release", files }));
    const api = await loadProductFunctionsV1(candidate, ["withLocalSiteCandidateV1"], {
      ...loader, ...publication, distributionFileWitness, createHash, mkdir, readFile, rm,
      dirname, isAbsolute, join, relative, resolve, sep,
      readNativeCallerAuthorityV1: () => ({ original: { buildMode: "release" }, sourceRoot: workspace }),
      sameCallerCheckoutV1: () => true,
      withArtifactDestinationTaskV1: async (_scratch: unknown, _invocation: unknown, run: Function) => run({ workspace, mode: "release", directory: scratch, control }),
      requirePinnedLocalSiteSelectionV1: (input: unknown, pinned: typeof pin) => {
        if (input !== invocation || pinned.lane !== lane || pinned.control !== control) throw Error("Foreign frozen lane");
        return { sourceRoot: frozen };
      },
    });
    const artifact = { path: output, owner: "fixture:release", files, control, recheck: async () => {} };
    for (const [source, expected] of [[undefined, fixture.workspace], [pin, fixture.frozen]] as const) {
      await api.withLocalSiteCandidateV1(
        { workspace, variant: "sample", contribution: "site/dev.json", invocation, scratch: {}, source },
        async (staged: { path: string }) => {
          expect(await readFile(join(staged.path, "404.html"), "utf8")).toContain(expected.title);
          expect(await readFile(join(staged.path, "site/icon.svg"), "utf8")).toBe(expected.icon);
          expect(await readFile(join(staged.path, "site/sample.svg"), "utf8")).toBe(expected.picture);
        },
        (_control: unknown, run: Function) => run(artifact),
      );
    }
    await expect(api.withLocalSiteCandidateV1(
      { workspace, variant: "sample", contribution: "site/dev.json", invocation, scratch: {}, source: { lane: {} } },
      () => { throw Error("Unexpected candidate"); },
      () => { throw Error("Unexpected Vite access"); },
    )).rejects.toThrow("Foreign frozen lane");
  } finally { await rm(dir, { recursive: true, force: true }); }
});
