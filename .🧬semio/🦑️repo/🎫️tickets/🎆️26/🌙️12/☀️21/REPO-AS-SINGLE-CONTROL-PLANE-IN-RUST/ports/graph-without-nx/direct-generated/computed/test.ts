/** 🧪️ The computed-import declarations hold against the real files, and the walk agrees with its cases and with esbuild. */
import { expect, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative, resolve } from "node:path";
import { build } from "esbuild";
import Ajv from "ajv/dist/2020";
import { computedSites, declarationPath, expand, repository, sourceText, walker, type Declaration } from "../../../🕸️graph/🎲️computed-imports/🟦️";
import schema from "../../../🕸️graph/🎲️computed-imports/🧬️schema/🔣️.json";
import cases from "./🔣️.json";

const root = resolve(import.meta.dirname, "../../../../../../../../..");

test("the parser counts the computed sites of each case", () => {
  for (const row of cases.sites) expect(computedSites(row.source).length, row.source).toBe(row.sites);
});

test("a digest moves only with the declarations the module name depends on", () => {
  for (const row of cases.digests) expect(computedSites(row.after).map((site) => site.digest).join() === computedSites(row.before).map((site) => site.digest).join(), row.id).toBe(row.same);
});

test("the walk reaches what each case declares, like esbuild where nothing is computed", async () => {
  for (const row of cases.reach) {
    const sandbox = realpathSync(mkdtempSync(join(tmpdir(), "computed-imports-")));
    try {
      const files: Record<string, string> = { "made/x.ts": "export const x = () => 1;", ...(row.files as Record<string, string>) };
      const digests = JSON.stringify(computedSites(files["main.ts"]!).map((site) => site.digest));
      for (const [path, text] of Object.entries(files)) {
        mkdirSync(dirname(join(sandbox, path)), { recursive: true });
        writeFileSync(join(sandbox, path), text.replace('"SITES"', digests));
      }
      const reach = walker(sandbox, Object.keys(files), cases.outputs)(["main.ts"], row.words);
      expect([...reach.generated], row.id).toEqual(row.generated);
      expect([...reach.static], row.id).toEqual(row.static);
      expect([...reach.undeclared], row.id).toEqual(row.undeclared);
      if (computedSites(files["main.ts"]!).length) continue;
      const bundle = await build({ absWorkingDir: sandbox, entryPoints: ["main.ts"], bundle: true, write: false, metafile: true, format: "esm", platform: "node", outdir: "out" });
      expect(Object.keys(bundle.metafile.inputs).some((input) => input.startsWith("made/")), row.id).toBe(row.generated.length > 0);
    } finally { rmSync(sandbox, { recursive: true }); }
  }
});

test("every declaration holds against the real files", () => {
  const { listed, outputs } = repository(root);
  const reach = walker(root, listed, outputs);
  const validate = new Ajv({ strict: false }).compile(schema);
  const found = listed.filter((path) => path.endsWith("/🎲️computed-imports/🔣️.json"));
  expect(found.length).toBeGreaterThan(0);
  for (const path of found) {
    const document: Record<string, Declaration> = JSON.parse(readFileSync(join(root, path), "utf8"));
    expect(validate(document), `${path} ${JSON.stringify(validate.errors)}`).toBe(true);
    for (const [name, declaration] of Object.entries(document)) {
      const loader = join(dirname(dirname(path)), name);
      expect(declarationPath(loader)).toBe(path);
      expect(existsSync(join(root, loader)), loader).toBe(true);
      const sites = computedSites(sourceText(join(root, loader)), basename(loader));
      expect(sites.map((site, at) => `${loader}:${site.line} ${site.digest === declaration.sites[at] ? "as declared" : site.digest}`), "a computed loader changed: read it again and record what it loads").toEqual(sites.map((site) => `${loader}:${site.line} as declared`));
      expect(sites.length, loader).toBe(declaration.sites.length);
      const generated = new Set<string>();
      for (const load of declaration.loads) {
        if (!("path" in load)) continue;
        const made = outputs.filter((output) => load.path === output.path || load.path.startsWith(`${output.path}/`)).map((output) => output.task);
        const files = expand(load.path, listed);
        expect(files.length + made.length, `${loader}: ${load.path}`).toBeGreaterThan(0);
        for (const task of [...made, ...reach(files).generated]) generated.add(task);
      }
      expect([...generated].sort(), loader).toEqual([...declaration.generated]);
    }
  }
}, 600000);
