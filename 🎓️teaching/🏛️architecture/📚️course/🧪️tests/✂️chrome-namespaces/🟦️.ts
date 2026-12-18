import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { transformSync } from "esbuild";
import { describe, expect, it } from "vitest";
import chromeNamespaces from "../../🏗️builder/🌐️vite/✂️chrome-namespaces/🔣️.json" with { type: "json" };
import { keepNamespaces } from "../../🏗️builder/🌐️vite/✂️chrome-namespaces/🟦️.ts";
import { courseChromeNamespaceProblems } from "../../🚀️deploy/🌐️site/🟦️.ts";

const framework = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../🧰️framework/🔨️modules/🖱️ui");
const evaluate = async (source: string): Promise<Record<string, Record<string, unknown>>> => import(`data:text/javascript;base64,${Buffer.from(transformSync(source, { loader: "ts", format: "esm" }).code).toString("base64")}`);

const expected = (tree: Record<string, unknown>, keep: readonly string[]): Record<string, unknown> => {
  const result: Record<string, unknown> = {};
  for (const path of keep) {
    const segments = path.split(".");
    let from: Record<string, unknown> = tree;
    let into = result;
    for (const [index, segment] of segments.entries()) {
      if (index === segments.length - 1) into[segment] = from[segment];
      else {
        into = (into[segment] ??= {}) as Record<string, unknown>;
        from = from[segment] as Record<string, unknown>;
      }
    }
  }
  return result;
};

describe("the chrome text namespaces of the course bundle", () => {
  it("keeps the named paths of every exported object, what lies below them and every other statement", async () => {
    const source = 'import type { Schema } from "./schema.ts";\nconst note = "kept";\nexport const en = {\n  a: { label: "A" },\n  "b": { label: "B", deep: { c: 1 } },\n  c: 3,\n} satisfies Schema;\nexport const de = { a: 1, b: 2 } as const;\nexport const unrelated = 5;\n';
    const kept = keepNamespaces(source, ["b.deep"]);
    expect(kept).toContain('const note = "kept";');
    expect(kept).toContain("export const unrelated = 5;");
    const module = await evaluate(kept);
    expect(module.en).toEqual({ b: { deep: { c: 1 } } });
    expect(module.de).toEqual({});
  });

  for (const { file, keep, cut } of chromeNamespaces) {
    it(`names every namespace of ${file} once, as kept or as cut, and cuts only the cut ones`, async () => {
      const source = readFileSync(resolve(framework, file), "utf8");
      const full = await evaluate(source);
      const [german, english] = Object.entries(full).filter(([name]) => /(?:De|En)$/u.test(name)).map(([, value]) => value);
      const roots = [...new Set([...keep.map((path) => path.split(".")[0]!), ...cut])].sort();
      expect(Object.keys(english!).sort()).toEqual(roots);
      expect(Object.keys(german!).sort()).toEqual(roots);
      const pruned = await evaluate(keepNamespaces(source, keep));
      for (const [name, value] of Object.entries(pruned).filter(([name]) => /(?:De|En)$/u.test(name))) expect(value, name).toEqual(expected(full[name]!, keep));
    });
  }

  it("fails an artifact whose script still names a cut namespace, in every spelling of a key", () => {
    expect(courseChromeNamespaceProblems(['t("ui.window.close")', "t(`ui.ribbon.parent.${id}`)", 'k="ui.windowSearch.action"'])).toEqual([]);
    expect(courseChromeNamespaceProblems(['t("ui.sync.attach.label")'])).toEqual(["a script names the chrome key ui.sync.*, whose texts the course bundle cuts"]);
    expect(courseChromeNamespaceProblems(["t(`ui.history.undo`)", "t('ui.plugins')"])).toHaveLength(2);
  });
});
