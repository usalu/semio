import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import ts from "typescript";
import { resolvePlaygroundBoot } from "@semio-tech/framework";
import { preparedWfcCatalogV1 } from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🧩️session-catalog/🟦️.ts";
import fixture from "../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🀄️wfc/🧩️session-catalog/🧪️tests/🔣️.json" with { type: "json" };
const authority = () => ({ maxBytes: 2097152, maxRows: 512, maxEdges: 4096, maxWork: 65536, deadlineMs: Date.now() + 30000, now: () => Date.now(), cancelled: () => false, progress: () => {} });
const compose = (entries: unknown = fixture.entries, playgrounds: unknown = fixture.playgrounds, session: unknown = fixture.session) => preparedWfcCatalogV1(entries, playgrounds, session, "https://site.example/", authority());
const result = compose(), db = new Database(":memory:");
try {
 const names = result.rows.playgrounds.map(row => row.variant).sort();
 const oracle = db.query("select (select count(*) from json_each(?1))=5 and not exists(select value from json_each(?1) except select value from json_each(?2)) ok").get(JSON.stringify(names), JSON.stringify(fixture.playgrounds.map(row => row.variant))) as { ok: number };
 assert.equal(oracle.ok, 1);
 for (const row of fixture.playgrounds) { const boot = resolvePlaygroundBoot(result.catalog, row.variant); assert.equal(boot.defaultAppId, row.app); assert.deepEqual(boot.plugins.map(plugin => plugin.pluginId), ["wfc"]); }
 assert.throws(() => compose(fixture.entries, fixture.playgrounds.slice(1)));
 assert.throws(() => compose(fixture.entries, fixture.playgrounds, { ...fixture.session, variant: "grid2d" }));
 assert.throws(() => compose(fixture.entries, fixture.playgrounds, { ...fixture.session, plugins: [] }));
 assert.throws(() => compose(fixture.entries, fixture.playgrounds, { ...fixture.session, plugins: [{ ...fixture.session.plugins[0], moduleUrl: "/wrong" }] }));
 assert.throws(() => compose(fixture.entries, fixture.playgrounds, { ...fixture.session, plugins: [{ ...fixture.session.plugins[0], consumes: ["wrong"] }] }));
 assert.throws(() => compose([...fixture.entries, fixture.entries[0]], fixture.playgrounds));
 for (const row of fixture.playgrounds) { const result = compose(fixture.entries, fixture.playgrounds, { ...fixture.session, variant: row.variant, defaultAppId: row.app }); assert.equal(resolvePlaygroundBoot(result.catalog, row.variant).defaultAppId, row.app); }
 const dependency = { ...fixture.entries[0]!, pluginId: "helper", directoryName: "🛠️helper", wasmOut: "helper" }, owner = { ...fixture.entries[0]!, dependsOn: ["helper"] }, helper = { ...fixture.session.plugins[0]!, pluginId: "helper", moduleUrl: "/🔌️plugin-modules/🛠️helper/🌉️bridge.js" };
 const held = { ...fixture.session, plugins: [{ ...fixture.session.plugins[0]!, dependencies: [{ pluginId: "helper" }] }, helper] };
 assert.deepEqual(resolvePlaygroundBoot(compose([owner, dependency], fixture.playgrounds, held).catalog, "bitmap").plugins.map(row => row.pluginId).sort(), ["helper", "wfc"]);
 assert.throws(() => compose([owner, dependency], fixture.playgrounds, { ...held, plugins: [held.plugins[0]] }));
 const wfc = "✏️s/🧑‍💻dev/🎭️variants/🀄️wfc", dev = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev", root = process.cwd();
 const entry = readFileSync(resolve(root, wfc, "🚀️entry/🟦️.ts"), "utf8"), config = readFileSync(resolve(root, wfc, "🏗️builder/🌐️vite/🟦️.ts"), "utf8"), local = readFileSync(resolve(root, wfc, "🧩️session-catalog/🌐️local.ts"), "utf8"), builder = readFileSync(resolve(root, dev, "🏗️builder/🌐️vite/🟦️.ts"), "utf8"), linker = readFileSync(resolve(root, dev, "🚚️distribution/🔗️linkage/🟦️.ts"), "utf8");
 assert.ok(entry.includes('from "@semio-tech/s-dev-catalog-ts"')); assert.ok(config.includes("localCatalogModule") && config.includes("parseGeneratedCatalogProjectionV1")); assert.ok(builder.includes('find: "@semio-tech/s-dev-catalog-ts", replacement: options.localCatalogModule'));
 for (const name of ["virtual:semio-playground-session", "virtual:semio-playground-plugins", "virtual:semio-playground-variants"]) { assert.ok(local.includes(name)); assert.ok(builder.includes(name)); }
 assert.ok(linker.includes("node:|virtual:|"));
 for (const [name, source] of [["entry.ts", entry], ["vite.ts", config], ["local.ts", local]]) assert.deepEqual(ts.transpileModule(source, { fileName: name, reportDiagnostics: true, compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.ESNext } }).diagnostics?.filter(row => row.category === ts.DiagnosticCategory.Error), []);
 console.log(JSON.stringify({ cases: 24, sqlite: true, viteAliases: true, routes: names }));
} finally { db.close(); }
