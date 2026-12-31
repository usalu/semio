import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "bun:test";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { resolvePlaygroundBoot } from "../../../../../🧰️framework/🔨️modules/🎠️kernel/🎮️playground-boot/🟦️.ts";
import { loadDevContribution } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import schema from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import { selectPlaygroundVariantV1, type EmbeddedSiteV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🟦️.ts";

const workspace = join(import.meta.dir, "../../../../..");
const manifest = Bun.TOML.parse(readFileSync(join(workspace, "🌎️hub/🧩️compositions/🔱️trinity/🧩️component/📦️packages/🦀️rust/Cargo.toml"), "utf8")) as { package: { metadata: { semio: { playground: { variant: string; app: string; devContribution?: string; aliases?: string[] }[] } } } };
const rows = manifest.package.metadata.semio.playground.map((row) => ({ ...row, pluginId: "trinity", aliases: row.aliases ?? [] }));
const owned = rows.filter((row) => row.devContribution !== undefined);
const contribution = loadDevContribution(workspace, owned[0]!)!;
const siteFile = join(workspace, contribution.site!);
const site = JSON.parse(readFileSync(siteFile, "utf8"));
const identity = JSON.parse(readFileSync(join(workspace, "✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🧩️session-catalog/🧬️schema/🔣️.json"), "utf8"));
const artifact = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting";

test("the site declares exactly the contribution's editor, in both languages, with its picture, example and engines", () => {
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "rewriting-site-test" });
  assert.equal(validate(site), true, JSON.stringify(validate.errors));
  assert.deepEqual(owned.map((row) => row.variant), ["trinity-rewriting"]);
  assert.deepEqual(identity, { variant: owned[0]!.variant, pluginId: owned[0]!.pluginId, app: owned[0]!.app });
  assert.deepEqual(site.editors.map((editor: { variant: string }) => editor.variant), owned.map((row) => row.variant));
  for (const editor of site.editors) assert.ok([...new Bun.Glob(`🏅️standards/*/🪆️subsets/*/📚️examples/*${editor.example}`).scanSync({ cwd: join(workspace, artifact), onlyFiles: false })].length > 0, editor.example);
  assert.deepEqual(site.engines, ["surface", "editor", "graph", "puzzle"]);
  for (const picture of [site.icon, ...site.editors.map((editor: { picture: string }) => editor.picture)]) assert.equal(new JSDOM(readFileSync(join(dirname(siteFile), picture), "utf8"), { contentType: "image/svg+xml" }).window.document.documentElement.localName, "svg", picture);
});

test("the root of the site boots the rewriting editor, whatever the address asks", () => {
  const catalog = { plugins: [{ pluginId: "trinity", moduleUrl: "https://studio.example/trinity.js", role: "plugin", dependsOn: [], contributes: [], consumes: [], activationEvents: [], capabilities: [], wasmOut: "trinity" }], extensions: [], playgrounds: rows, hosts: [], moduleUrl: (id: string) => `https://studio.example/${id}.js`, extensionModuleUrl: (id: string) => `https://studio.example/${id}.js` } as unknown as Parameters<typeof resolvePlaygroundBoot>[0];
  const variant = selectPlaygroundVariantV1({ built: owned[0]!.variant, playgrounds: rows, search: "?plugin=trinity-jack", site: { current: owned[0]!.variant } as EmbeddedSiteV1 });
  const boot = resolvePlaygroundBoot(catalog, variant);
  assert.equal(boot.defaultAppId, owned[0]!.app);
  assert.deepEqual(boot.plugins.map((plugin) => plugin.pluginId), ["trinity"]);
});
