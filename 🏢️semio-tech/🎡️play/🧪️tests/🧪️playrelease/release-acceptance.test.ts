import { expect, test } from "bun:test";
import { readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";
import ts from "typescript";
import fixture from "./release-acceptance.json";
import scopeFixture from "../🧪️playscopes/🧫️fixtures/🔣️.json";
import { Database } from "bun:sqlite";

const read = (path: string) => readFileSync(new URL("../../" + path, import.meta.url), "utf8");

test("the standalone Norm release target resolves to its registered runner", () => {
  const { target, command, handler } = fixture.standalone;
  const { targets } = JSON.parse(read("📋️project.json"));
  expect(targets[target].options.command).toBe(command);
  expect(targets[target].dependsOn).toContain(fixture.browserDependency);

  const script = ts.createSourceFile("script.ts", read("🔨️modules/🧪️e2e/📜️script.ts"), ts.ScriptTarget.Latest, true);
  const registrations: string[] = [];
  function visit(node: ts.Node) {
    if (ts.isCallExpression(node) && ts.isPropertyAccessExpression(node.expression) && node.expression.name.text === "register") {
      const [name, owner] = node.arguments;
      if (name && ts.isStringLiteral(name) && name.text === target && owner) registrations.push(owner.getText(script));
    }
    ts.forEachChild(node, visit);
  }
  visit(script);
  expect(registrations).toEqual([handler]);
});

for (const row of fixture.routeSelection) test(`route selection for ${row.source} source`, async () => {
  const { heldNormRouteEnvironmentV1 } = await import("../../🔨️modules/🧪️e2e/📦️release/🛣️norm-routes/🟦️.ts");
  const input = { NORM_ROUTE_IDS: row.requested, KEEP: "yes" };
  const environment = heldNormRouteEnvironmentV1(input, row.source as "live" | "snapshot");
  expect(environment.NORM_ROUTE_IDS ?? null).toBe(row.expected);
  expect(environment.KEEP).toBe(input.KEEP);
  expect(input.NORM_ROUTE_IDS).toBe(row.requested);
});

for (const row of fixture.moduleCohort) test(`exact Norm release cohort is ${row.name}`, async () => {
  const { requirePublishedNormComponentsV1 } = await import("../../🔨️modules/🧪️e2e/📦️release/🛣️norm-routes/cohort.ts");
  const expected = scopeFixture.find(item => item.scope === "standards")!.components;
  const published = [...expected.filter(id => !row.remove.includes(id)), ...row.append].reverse();
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`WITH expected AS (SELECT value AS id FROM json_each(?)),
      published AS (SELECT value AS id FROM json_each(?) WHERE value = 'norm' OR value GLOB 'norm-*')
      SELECT NOT EXISTS(SELECT id FROM expected EXCEPT SELECT id FROM published)
        AND NOT EXISTS(SELECT id FROM published EXCEPT SELECT id FROM expected)
        AND (SELECT count(*) FROM published) = (SELECT count(*) FROM expected) AS exact`)
      .get(JSON.stringify(expected), JSON.stringify(published)) as { exact: number };
    expect(Boolean(oracle.exact)).toBe(row.accepted);
    if (row.accepted) expect(() => requirePublishedNormComponentsV1(published, expected)).not.toThrow();
    else expect(() => requirePublishedNormComponentsV1(published, expected)).toThrow("Published Norm modules must match");
  } finally { db.close(); }
});

test("Norm release acceptance binds the publisher and both consumers in one captured task", () => {
  const { targets } = JSON.parse(read("📋️project.json"));
  const target = targets[fixture.target];
  expect(target?.options.command).toBe(fixture.command);
  expect(target.cache).toBe(false);
  expect(target.metadata.semio.orchestrator).toBe(true);
  expect(target.dependsOn).toEqual([...targets.build.dependsOn, fixture.browserDependency]);
  expect(target.dependsOn).toContain(fixture.catalogDependency);
  expect(targets["release-verify"].dependsOn).toContain(fixture.catalogDependency);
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


test("Norm release acceptance schedules the declared producer jobs and component passes", () => {
  const { targets } = JSON.parse(read("📋️project.json"));
  const declared = targets.build.metadata.semio.release;
  const db = new Database(":memory:");
  try {
    const actual = db.query(`WITH required AS (
      SELECT value AS id FROM json_each(?1, '$.prerequisites')
      UNION SELECT json_extract(value, '$.task') FROM json_each(?1, '$.jobs')
        WHERE json_type(value, '$.task') = 'text'
      UNION SELECT json_extract(value, '$.task') FROM json_each(?1, '$.passes')
        WHERE json_type(value, '$.task') = 'text'
      UNION SELECT ?2
    ), dependencies AS (SELECT value AS id FROM json_each(?3))
    SELECT
      (SELECT count(*) FROM (SELECT id FROM required EXCEPT SELECT id FROM dependencies)) AS missing,
      (SELECT count(*) FROM (SELECT id FROM dependencies EXCEPT SELECT id FROM required)) AS unexpected,
      (SELECT count(*) - count(DISTINCT id) FROM dependencies) AS duplicates`)
      .get(JSON.stringify(declared), fixture.browserDependency, JSON.stringify(targets[fixture.target].dependsOn));
    expect(actual).toEqual({ missing: 0, unexpected: 0, duplicates: 0 });
  } finally { db.close(); }
});

test("every held Play release target captures the Hub provenance source", () => {
  const { targets } = JSON.parse(read("📋️project.json"));
  const ownerRoot = fixture.provenanceOwner.split("/")[0];
  expect(readFileSync(new URL("../../../../" + fixture.provenanceOwner, import.meta.url), "utf8")).toContain("withReleaseJobPhasesV1");
  for (const [name, target] of Object.entries(targets) as [string, { metadata?: { semio?: { executionSource?: { kind: string; roots: string[] } } } }][]) {
    const source = target.metadata?.semio?.executionSource;
    if (source?.kind === "snapshot") expect(source.roots, name).toContain(ownerRoot);
  }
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
