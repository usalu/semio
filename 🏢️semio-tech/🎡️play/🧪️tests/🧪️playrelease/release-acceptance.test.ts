import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import fixture from "./release-acceptance.json";

const read = (path: string) => readFileSync(new URL("../../" + path, import.meta.url), "utf8");

test("Norm release acceptance binds the publisher and both consumers in one captured task", () => {
  const { targets } = JSON.parse(read("📋️project.json"));
  const target = targets[fixture.target];
  expect(target?.options.command).toBe(fixture.command);
  expect(target.cache).toBe(false);
  expect(target.metadata.semio.orchestrator).toBe(true);
  expect(target.dependsOn).toEqual([...targets.build.metadata.semio.release.prerequisites, fixture.browserDependency]);
  expect(target.metadata.semio.executionSource.roots).toEqual(targets.build.metadata.semio.executionSource.roots);

  const scripts = read("🔨️modules/📦️site/📜️script.ts");
  expect(scripts).toContain('.register("accept-release-norms", AcceptReleaseNormsScript)');
  const script = ts.createSourceFile("script.ts", read("🔨️modules/📦️site/🟦️.ts"), ts.ScriptTarget.Latest, true);
  const owner = script.statements.filter(ts.isFunctionDeclaration).find(node => node.name?.text === "runAcceptReleaseNormsScript")!;
  const calls: ts.CallExpression[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isCallExpression(node) && fixture.stages.includes(node.expression.getText(script))) calls.push(node);
    ts.forEachChild(node, visit);
  };
  visit(owner);
  expect(calls.map(call => call.expression.getText(script))).toEqual(fixture.stages);
  expect(calls[1].arguments[3]?.getText(script)).toBe("cohort");
  expect(calls[3].arguments[2]?.getText(script)).toBe('"snapshot"');
});

test("Play release links its component driver and site entry", async () => {
  const script = fileURLToPath(new URL("../../🔨️modules/📦️site/🟦️.ts", import.meta.url));
  const result = await Bun.build({ entrypoints: [script], target: "bun", write: false });
  expect(result.success).toBe(true);
});

test("Play links the React renderer and its browser assets", async () => {
  const renderer = fileURLToPath(new URL("../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🟦️.tsx", import.meta.url));
  const assets: Bun.BunPlugin = {
    name: "play-release-asset-link",
    setup(build) {
      build.onResolve({ filter: /\?(?:raw|url)$/ }, args => {
        const [specifier, query] = args.path.split("?");
        return { path: Bun.resolveSync(specifier!, args.resolveDir), namespace: query === "raw" ? "raw-file" : "url-file" };
      });
      build.onLoad({ filter: /.*/, namespace: "raw-file" }, async ({ path }) => ({
        contents: await Bun.file(path).text(), loader: "text",
      }));
      build.onLoad({ filter: /.*/, namespace: "url-file" }, async ({ path }) => {
        if (!await Bun.file(path).exists()) throw new Error(`Missing browser asset ${path}`);
        return { contents: path, loader: "text" };
      });
    },
  };
  const result = await Bun.build({
    entrypoints: [renderer], target: "browser", define: { "import.meta.vitest": "undefined" }, plugins: [assets], write: false,
  });
  expect(result.success).toBe(true);
});

test("Play can load the declared Puzzle WebAssembly command", async () => {
  const { targets } = JSON.parse(read("📋️project.json"));
  const job = targets.build.metadata.semio.release.jobs.find((row: { id: string }) => row.id === "puzzle-wasm");
  const entry = new URL("../../../../" + job.root + "/" + job.command[1], import.meta.url);
  const loaded = await import(fileURLToPath(entry));
  expect(loaded.WasmScript).toBeFunction();
});

test("Play includes every authored Norm route and opens it through the release driver", () => {
  const tests = new URL("../../../../✏️s/🔌️plugins/📕️norm/🧪️tests/🛣️browser-routes/🧪️tests/", import.meta.url);
  const entry = new URL("🟦️.ts", tests);
  const script = ts.createSourceFile("🟦️.ts", readFileSync(entry, "utf8"), ts.ScriptTarget.Latest, true);
  const imported = script.statements.filter(ts.isImportDeclaration).flatMap(node => {
    const source = node.moduleSpecifier;
    return ts.isStringLiteral(source) && source.text.startsWith("./") ? [source.text.slice(2)] : [];
  });
  const expected = readdirSync(tests, { withFileTypes: true })
    .filter(file => file.isFile() && file.name.endsWith(".ts") && file.name !== "🟦️.ts")
    .map(file => file.name).sort();
  expect(imported.sort()).toEqual(expected);
  const directPages = [entry, ...expected.map(file => new URL(file, tests))].flatMap(file => {
    const source = ts.createSourceFile(file.pathname, readFileSync(file, "utf8"), ts.ScriptTarget.Latest, true);
    const calls: string[] = [];
    function visit(node: ts.Node) {
      if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression)
          && ["newPage", "newContext"].includes(node.expression.name.text)) {
        const { line } = source.getLineAndCharacterOfPosition(node.getStart(source));
        calls.push(decodeURIComponent(file.pathname.split("/").at(-1)!) + ":" + (line + 1));
      }
      ts.forEachChild(node, visit);
    }
    visit(source);
    return calls;
  });
  expect(directPages).toEqual([]);
});
