import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";

const root = import.meta.dir;
const built = readFileSync(`${root}/🗑️generated/t/🔌️plugin-modules/💠️lowpoly/🌉️bridge.js`, "utf8");
const owner = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts", "utf8");
assert.match(owner, /const base = componentBaseFor\(component\);\s+void componentWasmSha256\(base\);\s+const \[hostModule, factory\]/u);
const source = built.replace("const base = componentBaseFor(component);\n  const [hostModule, factory]", "const base = componentBaseFor(component);\n  void componentWasmSha256(base);\n  const [hostModule, factory]");
assert.notEqual(source, built);
const helpers = source.slice(source.indexOf("const COMPONENT_RECEIPTS"), source.indexOf("export async function createActorApi")).replaceAll("import.meta.url", "moduleUrl");
const prefix = source.slice(source.indexOf("const base = componentBaseFor(component);"), source.indexOf("  if (typeof factory.instantiate")).replaceAll(/import\(versionedUrl\((.*?)\)\)/gu, "loadModule(versionedUrl($1))");
const run = new Function("fetch", "moduleUrl", "loadModule", "component", `${helpers}\nreturn (async () => { ${prefix} return (name) => contentAddressedCoreUrl(base, name); })();`);
const fixture = JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🧪️tests/receipt-schedule.json", "utf8"));
for (const digest of [fixture.digest, null]) {
  const events: string[] = [];
  let releaseReceipt!: (value: unknown) => void, releaseImports!: () => void;
  const receipt = new Promise((resolve) => { releaseReceipt = resolve; });
  const imports = new Promise<void>((resolve) => { releaseImports = resolve; });
  const pending = run(() => { events.push("receipt"); return receipt; }, "https://example.test/bridge.js?v=1", () => { events.push("import"); return imports; }, null) as Promise<(name: string) => Promise<string>>;
  using sqlite = new Database(":memory:");
  assert.equal(sqlite.query("select json(?) = json(?) as same").get(JSON.stringify(events), JSON.stringify(fixture.beforeImportsResolve)).same, 1);
  releaseImports();
  const core = await pending;
  releaseReceipt(digest === null ? { ok: false } : { ok: true, json: async () => ({ wasmSha256: digest }) });
  const url = new URL(await core("semio_hub_lowpoly_component.core.wasm.gz.bin"));
  assert.equal(url.searchParams.get(digest === null ? "v" : "h"), digest === null ? "1" : digest.slice(0, 32));
  assert.equal(events.filter((event) => event === "receipt").length, 1);
}
console.log("receipt overlaps imports; digest and fallback URLs pass");
