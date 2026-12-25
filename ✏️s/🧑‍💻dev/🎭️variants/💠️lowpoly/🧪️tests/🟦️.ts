import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "bun:test";
import Ajv from "ajv";
import { resolvePlaygroundBoot } from "../../../../../🧰️framework/🔨️modules/🎠️kernel/🎮️playground-boot/🟦️.ts";
import { loadDevContribution } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import schema from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import { selectPlaygroundVariantV1, type EmbeddedSiteV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🟦️.ts";

const workspace = join(import.meta.dir, "../../../../..");
const manifest = Bun.TOML.parse(readFileSync(join(workspace, "🌎️hub/🧩️compositions/💠️lowpoly/🧩️component/📦️packages/🦀️rust/Cargo.toml"), "utf8")) as { package: { metadata: { semio: { playground: { variant: string; app: string; devContribution: string; aliases?: string[] }[] } } } };
const rows = manifest.package.metadata.semio.playground.map((row) => ({ ...row, pluginId: "lowpoly", aliases: row.aliases ?? [] }));
const contribution = loadDevContribution(workspace, rows[0]!)!;
const siteFile = join(workspace, contribution.site!);
const site = JSON.parse(readFileSync(siteFile, "utf8"));

test("the site declares exactly the plugin's editors, in both languages, with their pictures", () => {
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "lowpoly-site-test" });
  assert.equal(validate(site), true, JSON.stringify(validate.errors));
  assert.deepEqual(site.editors.map((editor: { variant: string }) => editor.variant), rows.map((row) => row.variant));
  for (const editor of site.editors) assert.equal([...new Bun.Glob(`*/🏅️standards/*/🪆️subsets/*/📚️examples/*${editor.example}`).scanSync({ cwd: join(workspace, "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts"), onlyFiles: false })].length > 0, true, editor.example);
  for (const picture of [site.icon, ...site.editors.map((editor: { picture: string }) => editor.picture)]) assert.ok(existsSync(join(dirname(siteFile), picture)), picture);
});

test("one build boots the editor of the page it serves", () => {
  const catalog = { plugins: [{ pluginId: "lowpoly", moduleUrl: "https://studio.example/lowpoly.js", role: "plugin", dependsOn: [], contributes: [], consumes: [], activationEvents: [], capabilities: [], wasmOut: "lowpoly" }], extensions: [], playgrounds: rows, hosts: [], moduleUrl: (id: string) => `https://studio.example/${id}.js`, extensionModuleUrl: (id: string) => `https://studio.example/${id}.js` } as unknown as Parameters<typeof resolvePlaygroundBoot>[0];
  for (const built of rows) for (const row of rows) {
    const variant = selectPlaygroundVariantV1({ built: built.variant, playgrounds: rows, search: "", site: { current: row.variant } as EmbeddedSiteV1 });
    const boot = resolvePlaygroundBoot(catalog, variant);
    assert.equal(boot.defaultAppId, row.app);
    assert.deepEqual(boot.plugins.map((plugin) => plugin.pluginId), ["lowpoly"]);
  }
});
