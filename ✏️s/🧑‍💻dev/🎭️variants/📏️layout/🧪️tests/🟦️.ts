import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { existsSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "bun:test";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import { catalogBuildContributionV1 } from "../../../🧩️catalog/📣️publication/🟦️.ts";
import { loadDevContribution } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { omittedEnginesV1, OPTIONAL_ENGINES_V1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/⚙️engine/🧭️omission/🟦️.ts";
import { publishSiteV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import schema from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import { readEmbeddedSiteV1, siteExampleV1 } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🟦️.ts";

const workspace = join(import.meta.dir, "../../../../..");
const crate = "🌎️hub/🧩️compositions/📏️layout/🧩️component/📦️packages/🦀️rust";
const manifest = Bun.TOML.parse(readFileSync(join(workspace, crate, "Cargo.toml"), "utf8")) as { package: { metadata: { semio: { playground: { variant: string; devContribution: string }[] } } } };
const rows = manifest.package.metadata.semio.playground;
const contribution = loadDevContribution(workspace, rows[0]!)!;
const siteFile = () => join(workspace, contribution.site!);
const site = () => JSON.parse(readFileSync(siteFile(), "utf8"));

test("the site declares exactly the plugin's editor, in both languages, with an example the plugin ships", () => {
  const declaration = site();
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "layout-site-test" });
  assert.equal(validate(declaration), true, JSON.stringify(validate.errors));
  assert.deepEqual(declaration.editors.map((editor: { variant: string }) => editor.variant), rows.map((row) => row.variant));
  const examples = JSON.parse(readFileSync(join(workspace, "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/📚️examples/🛂️manifest.json"), "utf8")).examples.map((example: { id: string }) => example.id);
  for (const editor of declaration.editors) assert.ok(examples.includes(editor.example), editor.example);
});

test("every picture of the site is a well-formed svg", () => {
  const declaration = site();
  for (const picture of [declaration.icon, ...declaration.editors.map((editor: { picture: string }) => editor.picture)]) {
    const { document } = new JSDOM(readFileSync(join(dirname(siteFile()), picture), "utf8"), { contentType: "image/svg+xml" }).window;
    assert.equal(document.documentElement.localName, "svg", picture);
    assert.match(document.documentElement.getAttribute("viewBox")!, /^0 0 \d+ \d+$/u, picture);
  }
});

test("the build ships no optional engine, since the editor draws on a plain canvas", () => {
  assert.deepEqual(omittedEnginesV1(site().engines), Object.keys(OPTIONAL_ENGINES_V1));
});

test("publishing the declaration serves the editor at the root of a static host", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "layout-site-"));
  try {
    const build = join(root, "build"), destination = join(root, "destination");
    await mkdir(build, { recursive: true });
    await mkdir(destination, { recursive: true });
    await writeFile(join(build, "index.html"), '<!doctype html><html><head><title>os</title></head><body><div id="root"></div></body></html>');
    await writeFile(join(destination, "CNAME"), "layout.semio-tech.com");
    const report = await publishSiteV1({ buildOutput: build, siteRoot: dirname(siteFile()), site: site(), destination });
    assert.deepEqual(report.files.map((file) => file.path), [".nojekyll", "404.html", "index.html", "site/icon.svg", "site/layout.svg", "🧾️packed.json"]);
    const embedded = readEmbeddedSiteV1(new JSDOM(await readFile(join(destination, "index.html"), "utf8")).window.document)!;
    assert.equal(siteExampleV1(embedded), site().editors[0].example);
    assert.equal(await readFile(join(destination, "CNAME"), "utf8"), "layout.semio-tech.com");
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("the publication runs by script path, as the site notes call it, and a dry run writes nothing", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "layout-publish-"));
  try {
    const build = join(root, "build"), destination = join(root, "destination");
    await mkdir(build, { recursive: true });
    await writeFile(join(build, "index.html"), '<!doctype html><html><head><title>os</title></head><body><div id="root"></div></body></html>');
    const environment = Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith("SEMIO_SCRIPT_PROCESS_")));
    const output = execFileSync(process.execPath, [join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts"), "publish", "--build", build, "--contribution", rows[0]!.devContribution, "--variants", "layout", "--destination", destination, "--dry-run"], { cwd: workspace, env: environment, encoding: "utf8" });
    assert.match(output, /write index\.html[\s\S]*Would publish/u);
    assert.equal(existsSync(destination), false);
  } finally { await rm(root, { recursive: true, force: true }); }
}, 60000);

test("the plugin's build-site target publishes the layout release build", async () => {
  const { cacheInternals } = await import("../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs");
  const catalog = cacheInternals.collectPlaygroundCatalog([crate + "/Cargo.toml"], workspace, [catalogBuildContributionV1({ readText: (path: string) => readFileSync(join(workspace, path), "utf8") })]);
  const target = cacheInternals.pluginSiteTargetsForCrate(crate, catalog, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript", workspace)["build-site"];
  assert.deepEqual(target.dependsOn, ["@semio-tech/framework-os-dev:build-layout-react"]);
  assert.match(target.options.command, /publish --build "\.cache\/b\/p\/m\/vite\/release\/[0-9a-f]{16}\/out" --contribution "✏️s\/🧑‍💻dev\/🎭️variants\/📏️layout\/🧬️schema\/🔣️\.json" --variants layout$/u);
}, 60000);
