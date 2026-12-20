/** 🪦️ The funded retirement loader must remain resolvable in a relocated bundle. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("the authorizer bundler can capture each lazy funded owner", async () => {
  const source = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
  const loader = source.slice(source.indexOf("async function loadFundedRetirementV1"), source.indexOf('import{isNativePersistentStateChildV1}'));
  const paths = new Bun.Transpiler({ loader: "ts" }).scan(loader).imports.filter(row => row.kind === "dynamic-import").map(row => row.path).toSorted();
  const expected = ["./🪦️funded-retirement/🟦️.ts", "./🪦️funded-retirement/📓️intent/🟦️.ts", "./🪦️funded-retirement/🔣️schema.json", "../../🟦️.ts", "../../🌱️birth/🧾️claim/🟦️.ts"].toSorted();
  const old = expected.reduce((text, path) => text.replace(`import("${path}"`, `import(new URL("${path}",import.meta.url).href`), loader);
  expect(new Bun.Transpiler({ loader: "ts" }).scan(old).imports.filter(row => row.kind === "dynamic-import")).toHaveLength(0);
  using db = new Database(":memory:");
  expect(db.query("SELECT COUNT(DISTINCT value) AS count FROM json_each(?)").get(JSON.stringify(paths))).toEqual({ count: 5 });
  expect(paths).toEqual(expected);
  expect(loader).not.toContain("import.meta.url");
  expect(loader).toContain("Original funded retirement owner incomplete");
  const resolved: string[] = [];
  const bundle = await Bun.build({ entrypoints: ["/entry.ts"], target: "bun", splitting: false, plugins: [{ name: "captured", setup(build) {
    build.onResolve({ filter: /.*/ }, args => { if (args.path !== "/entry.ts") resolved.push(args.path); return { path: args.path, namespace: "captured" }; });
    build.onLoad({ filter: /.*/, namespace: "captured" }, args => args.path === "/entry.ts" ? { contents: `export ${loader}`, loader: "ts" } : args.path.endsWith(".json") ? { contents: "{}", loader: "json" } : { contents: "export const value = true;", loader: "js" });
  } }] });
  expect(bundle.success).toBe(true);
  expect(resolved.toSorted()).toEqual(expected);
});
