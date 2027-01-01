import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readdir, readFile, realpath, rename, rm, stat, symlink, writeFile } from "node:fs/promises";
import { readFileSync, writeFileSync } from "node:fs";
import { gunzipSync, gzipSync } from "node:zlib";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve, sep } from "node:path";
import { test } from "bun:test";
import Ajv from "ajv";
import artifactReferenceSchema from "../../../../../../🔨️modules/🧬️schema/🗿️artifact-reference/🔣️.json" with { type: "json" };
import ioSchema from "../../../../../../🔨️modules/🚪️io/🧬️schema/🔣️.json" with { type: "json" };
import { MODULE_EXTENSION_ROUTE, MODULE_PLUGIN_ROUTE } from "../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import { parseCatalogBuildContributionV1 } from "../../../🔌️plugin/📇️registry/📣️publication/🏗️build/🟦️.ts";
import axe from "axe-core";
import { computeAccessibleName } from "dom-accessibility-api";
import { JSDOM } from "jsdom";
import { parse, type DefaultTreeAdapterMap } from "parse5";
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import yargsParser from "yargs-parser";
import { parse as parseToml } from "smol-toml";
import { bootProgressScript } from "../../../../../../🔨️modules/🚥️boot-progress/🟦️.ts";
import { semioHostHtmlString } from "../../../../../../🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts";
import { applyUiPreferencesConfigMutation } from "../../../../../../🔨️modules/🎚️config/🧬️schema/🧬️mutations/🟦️.ts";
import { OsShellConfig } from "../../../../../../🔨️modules/🖥️platform/🟦️.ts";
import { packStaticSite } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { RUNTIME_BASE_META, runtimeBasePath } from "../../../../../../🔨️modules/🖼️assets/🌐️published-page/🟦️.ts";
import { parseDevContribution } from "../../🧩️contribution/🧬️schema/🟦️.ts";
import { prepareStaticSiteInstallationV1, withStaticSitePublicationLockV1 } from "../../🚚️distribution/🌐️static-site/📤️installation/🟦️.ts";
import { renderEditorPageV1, renderStartPageV1, type PlaygroundSiteV1 } from "../📄️pages/🟦️.ts";
import { firstDownloadBytesV1, listBuildOutputV1, parseSitePublishArgsV1, parseSitePromoteArgsV1, publishSiteV1, promoteSiteV1, readSitePromotionCandidateV1, SITE_MANIFEST } from "../📤️publication/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { readEmbeddedSiteV1, selectPlaygroundVariantV1, siteExampleV1, siteNavigationV1, type EmbeddedSiteV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };
import flowFixture from "./flow.json" with { type: "json" };
import adoption from "./adoption.json" with { type: "json" };
import previousManifest from "./previous-manifest.json" with { type: "json" };
import staticLocal from "./static-local.json" with { type: "json" };

const site = fixture.site as PlaygroundSiteV1;

test("variant contributions resolve their entry files and declared site assets", async () => {
  const workspace = join(import.meta.dir, "../../../../../../..");
  const variants = join(workspace, "✏️s", "🧑‍💻dev", "🎭️variants");
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "declared-playground-site" });
  let sites = 0;
  for await (const name of new Bun.Glob("*/🧬️schema/🔣️.json").scan({ cwd: variants, onlyFiles: true })) {
    const contribution = parseDevContribution(JSON.parse(await readFile(join(variants, name), "utf8")));
    for (const entry of [contribution.viteConfig, contribution.releaseViteConfig, contribution.browserEntry]) {
      if (entry) assert.ok((await stat(join(workspace, entry))).isFile(), entry);
    }
    if (!contribution.site) continue;
    const declarationPath = join(workspace, contribution.site);
    const declaration: PlaygroundSiteV1 = JSON.parse(await readFile(declarationPath, "utf8"));
    assert.ok(validate(declaration), `${contribution.site} ${JSON.stringify(validate.errors)}`);
    for (const asset of new Set([declaration.icon, ...declaration.editors.map(editor => editor.picture)])) {
      const file = join(dirname(declarationPath), asset);
      assert.ok((await stat(file)).isFile(), file);
    }
    sites++;
  }
  assert.ok(sites > 0);
});

test("the Flow contribution publishes its declared editor at the root", () => studio(async ({ build, destination }) => {
  const workspace = join(import.meta.dir, "../../../../../../..");
  const contribution = parseDevContribution(JSON.parse(await readFile(join(workspace, flowFixture.contribution), "utf8")));
  assert.equal(contribution.site, flowFixture.site);
  const manifest = parseToml(await readFile(join(workspace, flowFixture.manifest), "utf8")) as { package: { metadata: { semio: { playground: { variant: string; guests?: string[] }[] } } } };
  assert.deepEqual(manifest.package.metadata.semio.playground.find(({ variant }) => variant === flowFixture.variant)?.guests, flowFixture.guests);
  const siteFile = join(workspace, contribution.site!);
  const flow = JSON.parse(await readFile(siteFile, "utf8")) as PlaygroundSiteV1;
  const ajv = new Ajv({ strict: false });
  const validate = ajv.compile({ ...schema, $id: "flow-site-test" });
  assert.equal(validate(flow), true, ajv.errorsText(validate.errors));
  assert.deepEqual(flow.engines, flowFixture.engines);
  assert.deepEqual(flow.editors.map((editor) => editor.variant), [flowFixture.variant]);
  await publishSiteV1({ buildOutput: build, siteRoot: dirname(siteFile), site: flow, destination });
  const { document } = new JSDOM(await readFile(join(destination, "index.html"), "utf8")).window;
  assert.equal(document.title, flowFixture.title);
  assert.equal(readEmbeddedSiteV1(document)!.current, flowFixture.variant);
  for (const picture of [flow.icon, ...flow.editors.map((editor) => editor.picture)]) assert.ok((await readFile(join(dirname(siteFile), picture), "utf8")).includes("<svg"));
}));

async function tree(root: string, files: Record<string, string>): Promise<void> {
  for (const [path, content] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), content);
  }
}

async function studio(run: (paths: { build: string; data: string; destination: string }) => Promise<void>): Promise<void> {
  const root = await mkdtemp(resolve(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "site-"));
  try {
    const paths = { build: join(root, "build"), data: join(root, "data"), destination: join(root, "destination") };
    await tree(paths.build, fixture.build);
    await tree(paths.data, Object.fromEntries(fixture.pictures.map((name) => [name, `<svg xmlns="http://www.w3.org/2000/svg" data-name="${name}"/>`])));
    await tree(paths.destination, fixture.destination);
    await run(paths);
  } finally { await rm(root, { recursive: true, force: true }); }
}

/** 🔗️ Every `href` and `src` of a document, as the parse5 HTML parser sees them. */
function references(html: string): string[] {
  const found: string[] = [];
  const walk = (node: DefaultTreeAdapterMap["node"]): void => {
    if ("attrs" in node) for (const attribute of node.attrs) if (attribute.name === "href" || attribute.name === "src") found.push(attribute.value);
    if ("childNodes" in node) node.childNodes.forEach(walk);
    if ("content" in node) walk(node.content);
  };
  walk(parse(html));
  return found;
}

test("the site declaration and the manifest satisfy their schema under ajv", () => {
  const ajv = new Ajv({ strict: false });
  const validate = ajv.compile({ ...schema, $id: "site-test" });
  assert.equal(validate(site), true, ajv.errorsText(validate.errors));
  assert.equal(validate({ ...site, editors: [] }), false);
  assert.equal(validate({ ...site, title: { en: "Only English" } }), false);
  assert.equal(validate({ ...site, icon: "../icon.svg" }), false);
});

test("a contribution may declare its site inside its owner", () => {
  const owner = { ownerRoot: "a", viteConfig: "a/vite.ts", browserEntry: "a/entry.ts" };
  assert.equal(parseDevContribution({ ...owner, site: "a/site.json" }).site, "a/site.json");
  assert.throws(() => parseDevContribution({ ...owner, site: "b/site.json" }));
});

test("the booted variant stays within the built plugin", () => {
  for (const row of fixture.selection) {
    const embedded = row.site === null ? undefined : ({ current: row.site } as EmbeddedSiteV1);
    const select = () => selectPlaygroundVariantV1({ built: row.built, playgrounds: fixture.playgrounds, search: row.search, site: embedded });
    if (row.variant === null) assert.throws(select, row.id);
    else assert.equal(select(), row.variant, row.id);
  }
});

test("a retained site source is staged under its issued scratch and matches its artifact roster", () => studio(async ({ build, data, destination }) => {
  const files = Object.keys(fixture.build).sort(), owner = "fixture:site", scratch = join(dirname(build), "scratch");
  await mkdir(scratch);
  await writeFile(join(build, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files }));
  let observed = "";
  const request = { buildOutput: build, siteRoot: data, site, destination, sourceFiles: files, sourceArtifactOwner: owner, stagingRoot: scratch,
    pack: async (folder: string, signal?: AbortSignal) => { observed = dirname(folder); return listBuildOutputV1(folder, signal); } };
  await publishSiteV1(request);
  assert.equal(observed, await realpath(scratch));
  assert.deepEqual(await readdir(scratch), []);
  const markup = await readFile(join(destination, "index.html"), "utf8");
  const dom = new JSDOM(markup);
  const urls = [...dom.window.document.querySelectorAll("[href], [src]")].flatMap(element => [element.getAttribute("href"), element.getAttribute("src")].filter((value): value is string => value !== null));
  assert.deepEqual(references(markup).sort(), urls.sort());
  dom.window.close();
  await assert.rejects(publishSiteV1({ ...request, sourceFiles: files.slice(1) }), /roster/i);
  await assert.rejects(publishSiteV1({ ...request, sourceArtifactOwner: "other:owner" }), /owner/i);
  await assert.rejects(publishSiteV1({ ...request, stagingRoot: "relative-scratch" }), /absolute/i);
  await assert.rejects(publishSiteV1({ ...request, stagingRoot: dirname(build) }), /separate/i);
  await assert.rejects(publishSiteV1({ ...request, sourceFiles: undefined }), /complete/i);
}));

test("a publication writes the site, keeps foreign files and removes only its own", () => studio(async ({ build, data, destination }) => {
  const publish = (declaration = site, extra: { dryRun?: boolean; signal?: AbortSignal } = {}) => publishSiteV1({ buildOutput: build, siteRoot: data, site: declaration, destination, ...extra });
  const foreign = () => Promise.all(Object.keys(fixture.destination).map((path) => readFile(join(destination, path), "utf8")));
  const present = async () => (await listBuildOutputV1(destination)).map((file) => file.path).filter((path) => !(path in fixture.destination) && path !== SITE_MANIFEST).sort();

  const plan = await publish(site, { dryRun: true });
  assert.deepEqual(plan.files.map((file) => file.path), fixture.published);
  assert.deepEqual(plan.written, fixture.published);
  assert.deepEqual(await present(), []);

  const first = await publish();
  assert.deepEqual(await present(), fixture.published);
  assert.deepEqual(await foreign(), Object.values(fixture.destination));
  assert.equal(first.totalBytes, (await listBuildOutputV1(destination)).filter((file) => fixture.published.includes(file.path)).reduce((sum, file) => sum + file.bytes, 0));
  assert.deepEqual(JSON.parse(await readFile(join(destination, SITE_MANIFEST), "utf8")).files.map((file: { path: string }) => file.path), fixture.published);

  const again = await publish();
  assert.deepEqual([again.written, again.removed], [[], []]);

  const smaller = { ...site, editors: site.editors.slice(0, 1) };
  const second = await publish(smaller);
  assert.deepEqual(second.removed, ["alpha/index.html", "beta-2d/index.html", "site/beta-2d.svg"]);
  assert.deepEqual(await present(), fixture.published.filter((path) => !second.removed.includes(path)));
  assert.deepEqual(await foreign(), Object.values(fixture.destination));
  await assert.rejects(readFile(join(destination, "beta-2d/index.html")), { code: "ENOENT" });

  await writeFile(join(destination, "beta-2d"), "mine");
  await assert.rejects(publish(), /something else/);
  await rm(join(destination, "beta-2d"));
  await tree(destination, { "beta-2d/index.html": "mine" });
  await assert.rejects(publish(), /no publication wrote/);
  await assert.rejects(publish(smaller, { signal: AbortSignal.abort() }));
}));

test("versioned publications keep the assets used by open editors across later staging", () => studio(async ({ build, data, destination }) => {
  const declaration = { ...site, releaseAssets: true };
  const publish = (options: Pick<Parameters<typeof publishSiteV1>[0], "dryRun" | "deployedRelease" | "limits" | "signal" | "progress"> = {}) =>
    publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: declaration, ...options });
  const editor = join(destination, declaration.editors[0]!.variant, "index.html");
  const bootFile = "🧶️bundles/boot.js";
  const editorRoot = async () => {
    const { document } = new JSDOM(await readFile(editor, "utf8"), { url: "https://flow.test/alpha/" }).window;
    const base = document.querySelector(`meta[name="${RUNTIME_BASE_META}"]`)?.getAttribute("content");
    assert.match(base ?? "", /^\/r\/[a-f0-9]{12}\/$/u);
    const module = document.querySelector<HTMLTemplateElement>("template[data-site-editor-module]")!.content.querySelector<HTMLScriptElement>("script[src]")!;
    assert.equal(decodeURI(new URL(module.getAttribute("src")!, document.baseURI).pathname), base + bootFile);
    return base!;
  };

  const a = await publish(), first = await editorRoot();
  assert.equal(await readFile(join(destination, first, bootFile), "utf8"), fixture.build[bootFile]);
  assert.equal(a.release, first.split("/")[2]);
  assert.equal((await publish()).release, a.release);
  await writeFile(join(build, bootFile), "export const version = 2;");
  const draft = await publish({ dryRun: true });
  assert.equal(await editorRoot(), first);
  const originalReceipt = await readFile(join(destination, SITE_MANIFEST), "utf8");
  const controller = new AbortController();
  await assert.rejects(publish({ signal: controller.signal, progress: path => { if (path === "index.html") controller.abort(); } }), { name: "AbortError" });
  assert.equal(await editorRoot(), first);
  assert.equal(await readFile(join(destination, SITE_MANIFEST), "utf8"), originalReceipt);
  await assert.rejects(readFile(join(destination, "r", draft.release!, bootFile)), { code: "ENOENT" });
  const b = await publish();
  assert.equal(b.release, draft.release);
  const second = await editorRoot();
  assert.notEqual(first, second);
  assert.equal(await readFile(join(destination, second, bootFile), "utf8"), "export const version = 2;");
  assert.equal(await readFile(join(destination, first, bootFile), "utf8"), fixture.build[bootFile]);

  await writeFile(join(build, bootFile), "export const version = 3;");
  await assert.rejects(publish({ deployedRelease: "000000000000" }), /deployed release/);
  const c = await publish({ deployedRelease: b.release });
  assert.notEqual(await editorRoot(), second);
  assert.equal(await readFile(join(destination, first, bootFile), "utf8"), fixture.build[bootFile]);
  await writeFile(join(build, bootFile), "export const version = 4;");
  const d = await publish({ deployedRelease: c.release });
  await assert.rejects(readFile(join(destination, first, bootFile)), { code: "ENOENT" });
  assert.equal(await readFile(join(destination, second, bootFile), "utf8"), "export const version = 2;");
  assert.deepEqual((await publish()).written, []);
  assert.equal((await publish()).release, d.release);
  const manifest = JSON.parse(await readFile(join(destination, SITE_MANIFEST), "utf8"));
  const validate = new Ajv({ strict: false }).compile({ ...schema.$defs.SiteManifestV1, $defs: schema.$defs });
  assert.equal(validate(manifest), true, JSON.stringify(validate.errors));
  const retainedPath = join(destination, second, bootFile);
  await writeFile(retainedPath, "locally edited");
  await assert.rejects(publish(), /retained asset is missing or changed/);
  assert.equal(await readFile(retainedPath, "utf8"), "locally edited");
  await writeFile(retainedPath, "export const version = 2;");
  await assert.rejects(publish({ limits: { maxFileBytes: d.totalBytes, maxTotalBytes: d.totalBytes - 1 } }), /retained site.*budget/);
}));

test("identical existing files remain outside the publisher's ownership", () => studio(async ({ build, data, destination }) => {
  const publish = (declaration = site) => publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: declaration });
  const path = "site/beta-2d.svg";
  const contents = await readFile(join(data, site.editors[1]!.picture), "utf8");
  await tree(destination, { [path]: contents });
  const first = await publish();
  assert.ok(first.unchanged.includes(path));
  const manifest = JSON.parse(await readFile(join(destination, SITE_MANIFEST), "utf8")) as { files: { path: string }[] };
  assert.ok(!manifest.files.some((file) => file.path === path));
  await publish({ ...site, editors: site.editors.slice(0, 1) });
  assert.equal(await readFile(join(destination, path), "utf8"), contents);
}));

test("a publication preserves local edits to files marked for replacement or removal", () => studio(async ({ build, data, destination }) => {
  const publish = (declaration = site) => publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: declaration });
  await publish();
  const index = join(destination, "index.html"), removed = join(destination, "beta-2d", "index.html");
  const originalIndex = await readFile(index), originalManifest = await readFile(join(destination, SITE_MANIFEST));
  const smaller = { ...site, editors: site.editors.slice(0, 1) };
  const edited = fixture.foreignTemporaryName.contents;

  await writeFile(index, edited);
  await assert.rejects(publish(smaller), /locally edited site file: index\.html/);
  assert.equal(await readFile(index, "utf8"), edited);
  await writeFile(index, originalIndex);

  await writeFile(removed, edited);
  await assert.rejects(publish(smaller), /locally edited site file: beta-2d\/index\.html/);
  assert.equal(await readFile(removed, "utf8"), edited);
  assert.deepEqual(await readFile(index), originalIndex);
  assert.deepEqual(await readFile(join(destination, SITE_MANIFEST)), originalManifest);
}));

test("a publication is refused before anything is written", () => studio(async ({ build, data, destination }) => {
  const publish = (request: Partial<Parameters<typeof publishSiteV1>[0]> = {}) => publishSiteV1({ buildOutput: build, siteRoot: data, site, destination, ...request });
  await assert.rejects(publish({ limits: { maxFileBytes: 3, maxTotalBytes: 100000 } }), /over 3 bytes/);
  await assert.rejects(publish({ site: { ...site, budgetBytes: 10 } }), /budget/);
  await assert.rejects(publish({ destination: join(build, "inside") }), /contain/);
  const buildAlias = join(dirname(build), "build-alias");
  await symlink(build, buildAlias, "junction");
  await assert.rejects(publish({ destination: buildAlias }), /contain/);
  for (const reference of fixture.outside) {
    await writeFile(join(build, "index.html"), fixture.build["index.html"].replace("/🧶️bundles/boot.js", reference));
    await assert.rejects(publish(), /outside the site|does not hold/, reference);
  }
  await writeFile(join(build, "index.html"), fixture.build["index.html"]);
  await symlink(data, join(build, "linked"));
  await assert.rejects(publish(), /link/);
  await rm(join(build, "linked"));
  await writeFile(join(destination, SITE_MANIFEST), JSON.stringify({ version: 1, files: [{ path: "../data/icon.svg", bytes: 1, sha256: "0".repeat(64) }] }));
  await assert.rejects(publish(), /inside the site/);
  await writeFile(join(destination, SITE_MANIFEST), JSON.stringify({ version: 1, files: [{ path: "CNAME", bytes: 1, sha256: "0".repeat(64) }] }));
  await assert.rejects(publish(), /protected/);
  assert.deepEqual((await listBuildOutputV1(destination)).map((file) => file.path).sort(), [...Object.keys(fixture.destination), SITE_MANIFEST].sort());
}));

test("the packing step runs on a copy and publishes the packed cores", () => studio(async ({ build, data, destination }) => {
  const core = "\0asm".repeat(64), name = "🔌️plugin-modules/neutral/neutral.core.wasm";
  await tree(build, { [name]: core });
  const report = await publishSiteV1({ buildOutput: build, siteRoot: data, site, destination, pack: (folder, signal) => packStaticSite(folder, { signal, minimumPackedBytes: 8, partBytes: 16 }) });
  const parts = report.files.map((file) => file.path).filter((path) => path.startsWith(name + ".gz."));
  assert.ok(parts.length > 1);
  assert.equal(report.files.some((file) => file.path === name), false);
  assert.ok(report.files.some((file) => file.path === "🧾️packed.json"));
  assert.equal(gunzipSync(Buffer.concat(await Promise.all(parts.map((path) => readFile(join(destination, path)))))).toString(), core);
  assert.equal(await readFile(join(build, name), "utf8"), core);
  const listed = JSON.parse(await readFile(join(destination, SITE_MANIFEST), "utf8")).files.map((file: { path: string }) => file.path);
  assert.ok(parts.every((path) => listed.includes(path)));
  assert.deepEqual((await readdir(dirname(build))).sort(), ["build", "data", "destination", "destination.publishing.lock"]);
  await rm(join(build, name));
  const later = await publishSiteV1({ buildOutput: build, siteRoot: data, site, destination });
  assert.ok(parts.every((path) => later.removed.includes(path)));
}));

test("packing can rewrite a staged file without changing the compiled build", () => studio(async ({ build, data, destination }) => {
  const { path, contents } = fixture.packingRewrite;
  const original = await readFile(join(build, path), "utf8");
  await publishSiteV1({
    buildOutput: build, siteRoot: data, site, destination,
    pack: async (folder) => {
      await writeFile(join(folder, path), contents);
      return listBuildOutputV1(folder);
    },
  });
  assert.equal(await readFile(join(destination, path), "utf8"), contents);
  assert.equal(await readFile(join(build, path), "utf8"), original);
}));

test("another publisher holds the same destination lock through an alias", () => studio(async ({ build, data, destination }) => {
  const alias = join(dirname(destination), "alias");
  await symlink(destination, alias, "junction");
  const publish = () => publishSiteV1({ buildOutput: build, siteRoot: data, site, destination: alias });
  await withStaticSitePublicationLockV1(destination, async () => {
    await assert.rejects(publish(), /Publication already running/);
    await assert.rejects(readFile(join(destination, SITE_MANIFEST)), { code: "ENOENT" });
  });
  await publish();
  assert.ok(await readFile(join(destination, SITE_MANIFEST)));
}));

test("publication preserves a foreign file at the former temporary name", () => studio(async ({ build, data, destination }) => {
  const { path, contents } = fixture.foreignTemporaryName;
  await tree(destination, { [path]: contents });
  await publishSiteV1({ buildOutput: build, siteRoot: data, site, destination });
  assert.equal(await readFile(join(destination, path), "utf8"), contents);
}));

test("an interrupted publication can be retried into a new checkout folder", () => studio(async ({ build, data, destination }) => {
  const target = join(destination, "new", "checkout");
  const { path, contents } = fixture.publicationRetry;
  await tree(build, { [path]: contents });
  const request = { buildOutput: build, siteRoot: data, site, destination: target };
  const plan = await publishSiteV1({ ...request, dryRun: true });
  await assert.rejects(readdir(join(destination, "new")), { code: "ENOENT" });
  const cancellation = new AbortController();
  await assert.rejects(publishSiteV1({ ...request, signal: cancellation.signal, progress: () => cancellation.abort() }), { name: "AbortError" });
  await publishSiteV1(request);
  assert.equal(await readFile(join(target, path), "utf8"), contents);
  assert.deepEqual((await listBuildOutputV1(target)).map((file) => file.path).sort(), [...plan.files.map((file) => file.path), SITE_MANIFEST].sort());
}));

test("cancelling an update restores the previous Pages contents", () => studio(async ({ build, data, destination }) => {
  const request = { buildOutput: build, siteRoot: data, destination, site };
  const snapshot = async () => Promise.all((await listBuildOutputV1(destination)).map(async ({ path }) => [path, await readFile(join(destination, path), "utf8")]));
  await publishSiteV1(request);
  const previous = await snapshot();
  const { path, contents } = fixture.publicationRetry;
  await tree(build, { [path]: contents });
  const cancellation = new AbortController();
  await assert.rejects(publishSiteV1({ ...request, signal: cancellation.signal, progress: () => cancellation.abort() }), { name: "AbortError" });
  assert.deepEqual(await snapshot(), previous);
}));

test("a publication refuses a foreign directory at the installation path", () => studio(async ({ build, data, destination }) => {
  const work = `${destination}.publishing`;
  const { path, contents } = fixture.foreignTemporaryName;
  await tree(work, { [path]: contents });
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot: data, destination, site }), /not owned by the publisher/);
  assert.equal(await readFile(join(work, path), "utf8"), contents);
  await assert.rejects(readFile(join(destination, SITE_MANIFEST)), { code: "ENOENT" });
}));

test("an editor page says what loads, in the reader's language, before the shell arrives", () => {
  for (const row of fixture.language) {
    const { window } = new JSDOM(renderEditorPageV1(fixture.build["index.html"], site, "alpha", { firstOpeningBytes: 48_800_000 }), {
      url: "https://studio.example/alpha/",
      runScripts: "dangerously",
      beforeParse(window) {
        Object.defineProperty(window.navigator, "languages", { value: row.platform });
        if (row.stored !== null) window.localStorage.setItem("semio.os.config", JSON.stringify({ version: 1, preferences: { "os.config.ui-preferences": JSON.stringify({ version: 1, events: [{ mutation: "setLocale", locale: row.stored }] }) }, dockLayouts: { apps: {} }, dockUi: { apps: {} }, windowPanes: { apps: {} } }));
      },
    });
    assert.equal(window.document.documentElement.getAttribute("data-lang"), row.lang, row.id);
    const loading = window.document.querySelector("#root [data-site-loading]")!;
    const preview = loading.querySelector("img")!;
    assert.equal(preview.getAttribute("src"), "/site/alpha.svg", row.id);
    assert.equal(preview.getAttribute("alt"), "", row.id);
    assert.equal(preview.width / preview.height, 4 / 3, row.id);
    assert.match(loading.querySelector('[role="status"] span[lang="de"]')!.textContent!, /geladen/);
    assert.match(loading.textContent!, /49 MB/);
    assert.equal(loading.querySelector("a")!.getAttribute("href"), "/");
    if (row.lang !== null) assert.equal(window.document.title, `Alpha – Neutral studio`.replace("Neutral studio", site.title[row.lang as "en" | "de"]).replace("Alpha", site.editors[0]!.name[row.lang as "en" | "de"]), row.id);
    window.close();
  }
});

test("every editor page has its own title, description, icon and declaration", () => {
  for (const editor of site.editors) {
    const html = renderEditorPageV1(fixture.build["index.html"], site, editor.variant);
    const { document } = new JSDOM(html).window;
    assert.equal(document.documentElement.hasAttribute("lang"), false);
    assert.equal(document.title, `${editor.name.en} – ${site.title.en} · ${editor.name.de} – ${site.title.de}`);
    assert.equal(document.querySelector('meta[name="description"]')!.getAttribute("content"), `${editor.purpose.en} · ${editor.purpose.de}`);
    assert.deepEqual([...document.querySelectorAll('link[rel="icon"]')].map((link) => link.getAttribute("href")), [`/site/${editor.variant}.svg`]);
    const embedded = readEmbeddedSiteV1(document)!;
    assert.equal(embedded.current, editor.variant);
    assert.deepEqual(siteNavigationV1(embedded).editors.map((link) => [link.href, link.current]), site.editors.map((entry) => [`/${entry.variant}/`, entry.variant === editor.variant]));
    assert.ok(references(html).includes("/🧶️bundles/boot.js"));
    const page = new JSDOM(html, { url: `https://studio.example/${editor.variant}/?example=x` }).window.document;
    const stated = page.querySelector(`meta[name="${RUNTIME_BASE_META}"]`)!.getAttribute("content")!;
    assert.equal(runtimeBasePath(new URL(stated, page.baseURI).href), "/");
    assert.equal(runtimeBasePath(page.baseURI), `/${editor.variant}/`);
  }
});

function startPage(row: { stored: string | null; platform: string[] }, notFound = false) {
  return new JSDOM(renderStartPageV1(site, { notFound }), {
    url: "https://studio.example/",
    runScripts: "dangerously",
    beforeParse(window) {
      Object.defineProperty(window.navigator, "languages", { value: row.platform });
      window.matchMedia = ((media: string) => ({ matches: false, media, addEventListener() {} })) as unknown as typeof window.matchMedia;
      if (row.stored !== null) window.localStorage.setItem("semio.os.config", JSON.stringify({ version: 1, preferences: { "os.config.ui-preferences": JSON.stringify({ version: 1, events: [{ mutation: "setLocale", locale: row.stored }] }) }, dockLayouts: { apps: {} }, dockUi: { apps: {} }, windowPanes: { apps: {} } }));
    },
  });
}

test("the start page preselects a language and keeps a choice where the shell reads it", () => {
  for (const row of fixture.language) {
    const { window } = startPage(row);
    assert.equal(window.document.documentElement.getAttribute("data-lang"), row.lang, row.id);
    assert.deepEqual([...window.document.querySelectorAll('button[aria-pressed="true"]')].map((button) => button.getAttribute("data-locale")), row.lang === null ? [] : [row.lang], row.id);
    window.close();
  }
  const { window } = startPage(fixture.language[0]!);
  window.document.querySelector<HTMLButtonElement>('button[data-locale="de"]')!.click();
  assert.equal(window.document.documentElement.lang, "de");
  assert.equal(window.document.title, site.title.de);
  const config = new OsShellConfig({ get: (key) => window.localStorage.getItem(key) ?? undefined, set: (key, value) => window.localStorage.setItem(key, value), remove: (key) => window.localStorage.removeItem(key) } as ConstructorParameters<typeof OsShellConfig>[0]);
  const events = JSON.parse(config.getPreference("os.config.ui-preferences")!).events;
  assert.equal(events.reduce(applyUiPreferencesConfigMutation, {} as never).locale, "de");
  window.close();
});

test("the start page loads nothing of an editor and names the first download in both languages", () => {
  const html = renderStartPageV1(site, { firstOpeningBytes: 48_800_000 });
  const { document } = new JSDOM(html).window;
  assert.equal(document.querySelectorAll("script[src],link[rel=modulepreload],link[rel=preload]").length, 0);
  for (const locale of ["en", "de"]) assert.match(document.querySelector(`#first-opening span[lang="${locale}"]`)!.textContent!, /49 MB/);
  for (const link of document.querySelectorAll("main a")) assert.equal(link.getAttribute("aria-describedby"), "first-opening");
  assert.equal(renderStartPageV1(site).includes("first-opening"), false);
});

test("the start page is accessible, links every editor and nothing outside the site", async () => {
  for (const [row, notFound] of [[fixture.language[0]!, false], [fixture.language[1]!, true]] as const) {
    const { window } = startPage(row, notFound);
    const style = window.document.createElement("style");
    style.textContent = row.lang === null ? "" : `span[lang]:not([lang="${row.lang}"]){display:none}`;
    window.document.head.append(style);
    window.eval(axe.source);
    const report = await (window as unknown as { axe: typeof axe }).axe.run(window.document, { rules: { "color-contrast": { enabled: false }, "html-has-lang": { enabled: row.lang !== null } } });
    assert.equal(report.violations.map((violation) => violation.id).join(), "");
    const links = [...window.document.querySelectorAll("main a")];
    assert.equal(links.map((link) => link.getAttribute("href")).join(), "/alpha/?example=first-one,/beta-2d/");
    for (const [index, link] of links.entries()) {
      const name = computeAccessibleName(link);
      for (const locale of row.lang === null ? (["en", "de"] as const) : ([row.lang as "en" | "de"])) assert.ok(name.includes(site.editors[index]!.name[locale]), name);
    }
    window.close();
  }
  for (const reference of references(renderStartPageV1(site))) assert.match(reference, /^\/(?!\/)/);
});

test("the built shell page of the real generator takes the loading state", () => {
  const html = renderEditorPageV1(semioHostHtmlString({ title: "semio · os", entry: "/bundles/boot.js" }), site, "alpha");
  const { document } = new JSDOM(html).window;
  assert.ok(document.querySelector("#root [data-site-loading]"));
  assert.equal(readEmbeddedSiteV1(document)!.current, "alpha");
});

/** ⌨️ Nx's own argument forwarding, evaluated from the installed executor's source: loading that module needs the task runner's store. */
function nxArgumentInterpolation(): (command: string, options: object, forwardAllArgs: boolean) => string {
  const load = createRequire(import.meta.url);
  const source = readFileSync(join(dirname(load.resolve("nx/package.json")), "dist/src/executors/run-commands/run-commands.impl.js"), "utf8");
  const propKeys = /const propKeys = \[[^\]]*\];/u.exec(source)![0];
  const functions = source.slice(source.indexOf("function interpolateArgsIntoCommand")).replace(/^\/\/# sourceMappingURL=.*$/mu, "");
  return new Function("shell_quoting_1", `${propKeys}\n${functions}\nreturn interpolateArgsIntoCommand;`)(load(join(dirname(load.resolve("nx/package.json")), "dist/src/utils/shell-quoting.js")));
}

test("arguments the task runner forwards reach the publication unchanged", () => {
  const interpolate = nxArgumentInterpolation();
  const command = `"${process.execPath}" -e "console.log(JSON.stringify(process.argv.slice(1)))" -- --build out --contribution a.json --variants a,b`;
  for (const forwarded of [["--destination", "/a b/✏️site", "--dry-run", "--deployed-release", "0123456789ab"], ["--destination=/a b/✏️site", "--dry-run", "--deployed-release=0123456789ab"]]) {
    const parsedArgs = yargsParser(forwarded, { configuration: { "parse-numbers": false, "camel-case-expansion": false } });
    const full = interpolate(command, { __unparsed__: forwarded, parsedArgs, unknownOptions: {} }, true);
    const received = JSON.parse(execFileSync("/bin/sh", ["-c", full], { encoding: "utf8" }));
    assert.deepEqual(parseSitePublishArgsV1(received), { build: "out", contribution: "a.json", variants: ["a", "b"], destination: "/a b/✏️site", dryRun: true, deployedRelease: "0123456789ab" }, full);
  }
  assert.throws(() => parseSitePublishArgsV1(["--destination"]), /publish --build/);
});

test("an editor page carries what a visitor reads when the editor stops, in both languages", () => {
  const navigation = siteNavigationV1(readEmbeddedSiteV1(new JSDOM(renderEditorPageV1(fixture.build["index.html"], site, "alpha")).window.document)!);
  for (const text of Object.values(navigation.recovery)) for (const locale of ["en", "de"] as const) assert.ok(text[locale].length > 0 && !/plugin/iu.test(text[locale]), text[locale]);
  assert.equal(navigation.home.href, "/");
});

test("the first download counts what an editor loads, compressed, and one engine", () => studio(async ({ build }) => {
  const files = { "🧶️bundles/app.js": "a".repeat(5000), "🧶️bundles/app.js.map": "m".repeat(5000), "🧶️bundles/one/engine.wasm": "x", "🧶️bundles/two/engine.wasm": "abcdefghij".repeat(3), "🔌️plugin-modules/neutral/🔣️.json": "{}", "🔌️plugin-modules/neutral/🧾️sources.json": "[]", "picture.png": "p".repeat(5000) };
  await tree(build, files);
  const listed = Object.keys(files).map((path) => ({ path, bytes: 0 }));
  const sent = (path: keyof typeof files) => gzipSync(Buffer.from(files[path])).length;
  assert.equal(await firstDownloadBytesV1(build, listed, 100), 100 + sent("🧶️bundles/app.js") + sent("🔌️plugin-modules/neutral/🔣️.json") + Math.max(sent("🧶️bundles/one/engine.wasm"), sent("🧶️bundles/two/engine.wasm")));
  await assert.rejects(firstDownloadBytesV1(build, listed, 100, AbortSignal.abort()), { name: "AbortError" });
}));

test("the build-site target publishes a covering distribution of one contribution's playgrounds", async () => {
  const workspace = join(import.meta.dir, "../../../../../../..");
  const { cacheInternals } = await import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs");
  const buildCatalog = parseCatalogBuildContributionV1({ version: 1, projectRoot: "owners", project: "@fixture/catalog", generateTarget: "generate", inputs: [], publication: { version: 1, ownerRoot: "owners/catalog", outputRoot: "owners/catalog/out", contributions: [{ ownerRoot: "owners", packageRoots: ["owners/component"] }] } });
  const row = (variant: string, engines: string[] = []) => ({ variant, cratePath: "owners/component", pluginId: "neutral", devContribution: "owners/dev.json", engines, buildCatalog });
  const targets = cacheInternals.pluginSiteTargetsForCrate("owners/component", [row("alpha"), row("beta-2d", ["engine"])], "staging", workspace);
  const target = targets["build-site"];
  assert.ok(target);
  assert.deepEqual(target.dependsOn, ["@semio-tech/framework-os-dev:build-beta-2d-react"]);
  const metadata = target.metadata?.semio;
  assert.ok(metadata && typeof metadata === "object" && "sourceInputObservation" in metadata);
  assert.equal(metadata.sourceInputObservation, "freshness");
  const command = target.options?.command;
  assert.ok(typeof command === "string");
  assert.match(command, /🌐️site\/📜️script\.ts" publish --build "\.cache\/b\/p\/m\/vite\/release\/[0-9a-f]{16}\/out" --contribution "owners\/dev\.json" --variants alpha,beta-2d$/u);
  const configurations = target.configurations;
  assert.ok(configurations && typeof configurations === "object" && "prototype" in configurations);
  const prototype = configurations.prototype;
  assert.ok(prototype && typeof prototype === "object" && "command" in prototype && typeof prototype.command === "string");
  assert.match(prototype.command, /vite\/prototype\//u);
  assert.equal(cacheInternals.pluginSiteTargetsForCrate("owners/component", [row("alpha", ["one"]), row("beta-2d", ["two"])], "staging", workspace)["build-site"], undefined);
}, 60000);

test("the start page says above the cards what this browser cannot do, in both languages, and nothing when it can", () => {
  for (const row of [{ jspi: false, storage: true, shown: ["support-none", "alert"] }, { jspi: true, storage: false, shown: ["support-unsaved", "status"] }, { jspi: true, storage: true, shown: [] }]) {
    const { window } = new JSDOM(renderStartPageV1(site), {
      url: "https://studio.example/",
      runScripts: "dangerously",
      beforeParse(window) {
        window.matchMedia = ((media: string) => ({ matches: false, media, addEventListener() {} })) as unknown as typeof window.matchMedia;
        Object.assign(window, { WebAssembly: { compileStreaming() {}, ...(row.jspi ? { Suspending() {}, promising() {} } : {}) }, DecompressionStream: class {}, Worker: class { constructor(_url: string, options: { type: string }) { void options.type; } terminate() {} }, ...(row.storage ? { indexedDB: {} } : {}) });
        Object.defineProperty(window.navigator, "locks", { value: {} });
      },
    });
    const shown = [...window.document.querySelectorAll<HTMLElement>("main [id^=support-]")].filter((notice) => !notice.hidden);
    assert.deepEqual(shown.flatMap((notice) => [notice.id, notice.getAttribute("role")]), row.shown);
    for (const notice of shown) {
      assert.deepEqual([...notice.querySelectorAll("span")].map((span) => span.lang), ["en", "de"]);
      assert.ok(notice.compareDocumentPosition(window.document.querySelector("nav")!) & window.Node.DOCUMENT_POSITION_FOLLOWING);
    }
    assert.equal(window.document.querySelectorAll("nav li a").length, site.editors.length);
    window.close();
  }
});

test("a site with one editor is that editor at its root", () => studio(async ({ build, data, destination }) => {
  const single = { ...site, editors: site.editors.slice(0, 1) };
  const report = await publishSiteV1({ buildOutput: build, siteRoot: data, site: single, destination });
  assert.deepEqual(report.files.map((file) => file.path), fixture.single.published);
  const { document } = new JSDOM(await readFile(join(destination, "index.html"), "utf8")).window;
  const embedded = readEmbeddedSiteV1(document)!;
  assert.equal(siteExampleV1(embedded), fixture.single.example);
  assert.deepEqual(siteNavigationV1(embedded).editors.map((link) => link.href), [fixture.single.address]);
  assert.equal(document.title, `${site.title.en} · ${site.title.de}`);
  assert.ok(document.querySelector("#root [data-site-loading]"));
  assert.equal(document.querySelector("#root [data-site-loading] a"), null);
  const missing = await readFile(join(destination, "404.html"), "utf8");
  assert.deepEqual([...new JSDOM(missing).window.document.querySelectorAll("main a")].map((link) => link.getAttribute("href")), fixture.single.cards);
  const { window } = new JSDOM(missing, { url: "https://studio.example/gone?plugin=alpha", runScripts: "dangerously", beforeParse: (window) => { window.matchMedia = ((media: string) => ({ matches: false, media, addEventListener() {} })) as unknown as typeof window.matchMedia; } });
  assert.equal(window.location.pathname, "/gone");
  window.close();
}));

test("publication rejects module descriptors that the browser would refuse", () => studio(async ({ build, data, destination }) => {
  const ajv = new Ajv({ strict: false }).addSchema(artifactReferenceSchema).addSchema(ioSchema);
  const admit = ajv.getSchema(`${ioSchema.$id}#/$defs/IoEntryDescriptor`)!;
  const { valid, stale } = fixture.descriptorIoAdmission;
  assert.equal(admit(valid), true, JSON.stringify(admit.errors));
  assert.equal(admit(stale), false);
  const publish = () => publishSiteV1({ buildOutput: build, siteRoot: data, site, destination });
  for (const route of [MODULE_PLUGIN_ROUTE, MODULE_EXTENSION_ROUTE]) {
    const path = route.slice(1) + "/neutral/🔣️.json";
    const document = (entry: unknown) => JSON.stringify({ contributions: { ioEntries: [entry] } });
    await tree(build, { [path]: document(stale) });
    await assert.rejects(publish(), (error: Error) => error.message.includes(path) && /IO contract fields do not match/u.test(error.message));
    assert.equal(await readFile(join(destination, "CNAME"), "utf8"), fixture.destination.CNAME);
    if (route === MODULE_PLUGIN_ROUTE) await assert.rejects(readFile(join(destination, SITE_MANIFEST)), { code: "ENOENT" });
    await tree(build, { [path]: document(valid) });
    await publish();
    assert.equal(await readFile(join(destination, path), "utf8"), document(valid));
    await assert.rejects(publishSiteV1({
      buildOutput: build, siteRoot: data, site, destination,
      pack: async (folder) => {
        await writeFile(join(folder, path), document(stale));
        return listBuildOutputV1(folder);
      },
    }), (error: Error) => error.message.includes(path) && /IO contract fields do not match/u.test(error.message));
    assert.equal(await readFile(join(destination, path), "utf8"), document(valid));
  }
}));

test("a browser descriptor over its decoded text bound cannot be published", () => studio(async ({ build, data, destination }) => {
  const path = MODULE_PLUGIN_ROUTE.slice(1) + "/neutral/🔣️.json";
  const limit = 16_777_216;
  const exact = JSON.stringify({ padding: "", contributions: { ioEntries: [] } });
  const oversized = exact.replace('""', '"' + "a".repeat(limit - exact.length + 1) + '"');
  await tree(build, { [path]: oversized });
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: { ...site, budgetBytes: limit * 2 } }),
    (error: Error) => error.message.includes(path) && /descriptor text exceeds its code-unit bound/u.test(error.message));
  await assert.rejects(readFile(join(destination, SITE_MANIFEST)), { code: "ENOENT" });
}));

test("a publication ships the files its plugins declare and refuses other bytes", () => studio(async ({ build, data, destination }) => {
  const name = "🧰️framework/🔨️modules/🖼️assets/🔤️fonts/a.ttf", assets = join(data, "workspace"), body = "font bytes";
  const sha256 = execFileSync("openssl", ["dgst", "-sha256", "-r"], { input: body }).toString().split(" ")[0]!;
  const declare = (digest: string) => tree(build, { "🔌️plugin-modules/a/🔣️.json": JSON.stringify({ assets: [{ name, sizeBytes: body.length, sha256: digest }, { name: "example body", sizeBytes: 1, sha256: digest }] }) });
  const publish = () => publishSiteV1({ buildOutput: build, siteRoot: data, site, destination, assetRoot: assets });
  await declare(sha256);
  await assert.rejects(publish, /Missing package asset/u);
  await tree(assets, { [name]: body });
  await publish();
  assert.equal(await readFile(join(destination, "renderer-modules/package-assets", name), "utf8"), body);
  await declare("0".repeat(64));
  await assert.rejects(publish, /differs from its declaration/u);
}));

test("the published editor activates verified module URLs only on a supporting browser", () => {
  const { preload, entry, assetBase, cases } = fixture.editorModuleDelivery;
  const shell = fixture.build["index.html"].replace("</head>", `<link rel="modulepreload" href="${preload}" crossorigin="anonymous"></head>`);
  const html = renderEditorPageV1(shell, site, "alpha", { assetBase });
  const expected = [preload, entry].map((asset) => assetBase + asset.slice(1));
  assert.deepEqual(references(html).filter((asset) => expected.includes(asset)), expected);
  for (const row of cases) {
    const { window } = new JSDOM(html, {
      url: "https://studio.example/alpha/",
      runScripts: "dangerously",
      beforeParse(view) {
        Object.defineProperty(view, "matchMedia", { value: () => ({ matches: false }) });
        Object.assign(view, { WebAssembly: { compileStreaming() {}, ...(row.jspi ? { Suspending() {}, promising() {} } : {}) }, DecompressionStream: class {}, Worker: class { constructor(_url: string, options: { type: string }) { void options.type; } terminate() {} }, ...(row.storage ? { indexedDB: {} } : {}) });
        Object.defineProperty(view.navigator, "locks", { value: {} });
      },
    });
    try {
      const active = [...window.document.querySelectorAll('link[rel="modulepreload"][href],script[type="module"][src]')];
      assert.deepEqual(active.map((tag) => tag.getAttribute("href") ?? tag.getAttribute("src")), row.activate ? expected : []);
      if (row.activate) assert.equal(active[0]!.getAttribute("crossorigin"), "anonymous");
      assert.ok(window.document.querySelector('link[rel="stylesheet"]'));
    } finally {
      window.close();
    }
  }
});

test("an unsupported editor page announces one capability failure and does not offer a futile reload", async () => {
  for (const row of fixture.startupCapability) {
    const source = row.failsDuringParsing ? fixture.build["index.html"].replace("</body>", `<script>window.dispatchEvent(new Event("unhandledrejection"));</script></body>`) : fixture.build["index.html"];
    const shell = row.shellOwnsNotice ? source.replace("<body>", () => `<body><script>${bootProgressScript(["jspi"], "#root [data-ready]", "[]")}</script>`) : source;
    const { window } = new JSDOM(renderEditorPageV1(shell, site, "alpha"), {
      url: "https://studio.example/alpha/",
      runScripts: "dangerously",
      beforeParse(view) {
        Object.defineProperty(view, "matchMedia", { value: () => ({ matches: false }) });
        Object.defineProperty(view, "WebAssembly", { value: {} });
      },
    });
    try {
      if (window.document.readyState === "loading") await new Promise<void>((ready) => window.document.addEventListener("DOMContentLoaded", () => ready(), { once: true }));
      window.dispatchEvent(new window.Event("unhandledrejection"));
      const visibleAlerts = [...window.document.querySelectorAll("[role=alert]")].filter((alert) => !alert.closest("[hidden]"));
      assert.deepEqual(visibleAlerts.map((alert) => alert.id), row.alerts);
      assert.equal(!window.document.querySelector<HTMLElement>("[data-site-startup-failure]")!.hidden, row.recovers);
    } finally {
      window.close();
    }
  }
});

test("the editor loading page is visible immediately and explains disabled JavaScript", () => {
  const shell = semioHostHtmlString({ title: "semio · os", entry: "/bundles/boot.js" });
  const html = renderEditorPageV1(shell, site, "alpha");
  const { window } = new JSDOM(html);
  assert.equal(window.getComputedStyle(window.document.body).visibility, "visible");
  const loading = window.document.querySelector("[data-site-loading]")!;
  assert.equal(window.getComputedStyle(loading.querySelector('[role="status"]')!).display, "none");
  assert.match(loading.textContent!, /The editors need JavaScript/);
  assert.match(loading.textContent!, /Die Editoren brauchen JavaScript/);
  const enabled = new JSDOM(html, {
    url: "https://studio.example/alpha/",
    runScripts: "dangerously",
    beforeParse(window) { Object.defineProperty(window, "matchMedia", { value: () => ({ matches: false }) }); },
  }).window;
  assert.equal(enabled.getComputedStyle(enabled.document.body).visibility, "visible");
  assert.notEqual(enabled.getComputedStyle(enabled.document.querySelector('[data-site-loading] [role="status"]')!).display, "none");
  enabled.close();
  window.close();
});


test("promotion installs only the pinned current release with exact bytes", () => studio(async ({ build, data, destination }) => {
  const candidate = join(dirname(destination), "candidate");
  const publish = () => publishSiteV1({ buildOutput: build, siteRoot: data, destination: candidate, site: { ...site, releaseAssets: true } });
  const old = await publish();
  await writeFile(join(build, "🧶️bundles/boot.js"), "export const version = 2;");
  const latest = await publish();
  const receipt = await readFile(join(candidate, SITE_MANIFEST));
  const pin = createHash("sha256").update(receipt).digest("hex");
  const view = await readSitePromotionCandidateV1(candidate, pin);
  assert.equal(view.release, latest.release);
  assert.ok(view.files.some(file => file.path.startsWith(`r/${latest.release}/`)));
  assert.ok(view.files.every(file => !file.path.startsWith(`r/${old.release}/`)));
  const plan = await promoteSiteV1({ candidate, receiptSha256: pin, destination, dryRun: true });
  assert.equal(plan.release, latest.release);
  assert.deepEqual(await readFile(join(destination, "CNAME"), "utf8"), fixture.destination.CNAME);
  const accepted = new Map(await Promise.all(view.files.map(async file => [file.path, await readFile(join(candidate, file.path))] as const)));
  let mutated = false;
  await promoteSiteV1({ candidate, receiptSha256: pin, destination, progress: () => { if (!mutated) { mutated = true; writeFileSync(join(candidate, "index.html"), "changed during installation"); } } });
  assert.equal(mutated, true);
  for (const file of view.files) assert.deepEqual(await readFile(join(destination, file.path)), accepted.get(file.path), file.path);
  await writeFile(join(candidate, "index.html"), accepted.get("index.html")!);
  const cliDestination = join(dirname(destination), "cli-destination");
  execFileSync("repo", ["tools", "exec", "--light", "bun", "--", join(import.meta.dir, "../📜️script.ts"), "promote", "--candidate", candidate, "--receipt-sha256", pin, "--destination", cliDestination], { cwd: process.cwd(), env: process.env });
  for (const file of view.files) assert.deepEqual(await readFile(join(cliDestination, file.path)), accepted.get(file.path), file.path);
  assert.deepEqual(await readFile(join(destination, "CNAME"), "utf8"), fixture.destination.CNAME);
  assert.deepEqual((await promoteSiteV1({ candidate, receiptSha256: pin, destination })).written, []);
  await assert.rejects(promoteSiteV1({ candidate, receiptSha256: "0".repeat(64), destination }), /receipt|digest/i);
  await writeFile(join(candidate, view.files.find(file => file.path.startsWith(`r/${latest.release}/`))!.path), "tampered");
  await assert.rejects(promoteSiteV1({ candidate, receiptSha256: pin, destination }), /changed|digest/i);
}));

test("the previous manifest pin survives an interrupted promotion and rejects a different installed preview", () => studio(async ({ destination }) => {
  const name = "semio-release.json";
  const digest = (body: string) => createHash("sha256").update(body).digest("hex");
  const receipt = (files: Record<string, string>) => JSON.stringify({
    version: 1, files: Object.entries(files).map(([path, body]) => ({ path, bytes: Buffer.byteLength(body), sha256: digest(body) })),
  });
  const preview = { "index.html": "<title>Preview</title>", [name]: previousManifest.preview };
  const release = { "index.html": "<title>Release</title>", [name]: previousManifest.release };
  const candidate = join(dirname(destination), "accepted");
  await tree(destination, { ...preview, [SITE_MANIFEST]: receipt(preview) });
  await tree(candidate, { ...release, [SITE_MANIFEST]: receipt(release) });
  const args = ["--candidate", candidate, "--receipt-sha256", digest(receipt(release)), "--destination", destination, "--previous-manifest-sha256", digest(preview[name])];
  const request = parseSitePromoteArgsV1(args);
  assert.throws(() => parseSitePromoteArgsV1([...args.slice(0, -1), "invalid"]));
  assert.equal(request.previousManifestSha256, digest(preview[name]));
  await promoteSiteV1({ ...request, dryRun: true });

  await writeFile(join(destination, name), previousManifest.altered);
  for (const dryRun of [true, false]) {
    await assert.rejects(promoteSiteV1({ ...request, dryRun }), /previous manifest.*changed/i);
    assert.equal(await readFile(join(destination, "index.html"), "utf8"), preview["index.html"]);
    assert.equal(await readFile(join(destination, name), "utf8"), previousManifest.altered);
  }
  await writeFile(join(destination, name), preview[name]);

  const { work, staged } = await prepareStaticSiteInstallationV1(destination);
  await tree(work, { "journal.json": JSON.stringify({ remove: [name], add: [name] }), ["old/" + name]: preview[name] });
  await tree(staged, { [name]: release[name] });
  await rename(join(staged, name), join(destination, name));
  const report = await promoteSiteV1(request);
  assert.ok(report.written.includes(name));
  assert.equal(await readFile(join(destination, "index.html"), "utf8"), release["index.html"]);
  assert.equal(await readFile(join(destination, name), "utf8"), release[name]);
  assert.equal(await readFile(join(destination, "CNAME"), "utf8"), fixture.destination.CNAME);
  await assert.rejects(readdir(work), { code: "ENOENT" });

  const cliTarget = join(dirname(destination), "cli-preview");
  await tree(cliTarget, { ...preview, [SITE_MANIFEST]: receipt(preview), CNAME: fixture.destination.CNAME });
  const cliArgs = args.map(value => value === destination ? cliTarget : value);
  const publisher = relative(process.cwd(), join(import.meta.dir, "../📜️script.ts")).split(sep).join("/");
  const cli = (extra: string[]) => execFileSync("repo", [publisher, "promote", ...extra], { cwd: process.cwd(), env: process.env, stdio: "pipe", timeout: 10000 });
  assert.throws(() => cli([...cliArgs.slice(0, -1), digest(previousManifest.altered)]), /previous manifest.*changed/i);
  assert.equal(await readFile(join(cliTarget, name), "utf8"), preview[name]);
  cli(cliArgs);
  assert.equal(await readFile(join(cliTarget, name), "utf8"), release[name]);
  assert.equal(await readFile(join(cliTarget, "CNAME"), "utf8"), fixture.destination.CNAME);
}));


test("digest-bound adoption replaces only an authorized unmanaged candidate file", () => studio(async ({ destination }) => {
  const candidate = join(dirname(destination), "candidate"), path = adoption.path;
  await tree(candidate, { [path]: adoption.after });
  const digest = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
  const receipt = JSON.stringify({ version: 1, files: [{ path, bytes: Buffer.byteLength(adoption.after), sha256: digest(adoption.after) }] });
  await writeFile(join(candidate, SITE_MANIFEST), receipt);
  await writeFile(join(destination, path), adoption.before);
  await writeFile(join(destination, "untouched.txt"), "keep");
  const grant = { path, sha256: adoption.sha256 }, request = { candidate, receiptSha256: digest(receipt), destination, adopt: [grant] };
  const validate = new Ajv({ strict: false }).compile({ ...schema.$defs.SitePromotionV1, $defs: schema.$defs });
  assert.equal(validate(request), true, JSON.stringify(validate.errors));
  assert.equal(validate({ ...request, adopt: [{ ...grant, sha256: "bad" }] }), false);
  assert.deepEqual(parseSitePromoteArgsV1(["--candidate", candidate, "--receipt-sha256", request.receiptSha256, "--destination", destination, "--adopt", path + "=" + grant.sha256]).adopt, [grant]);
  await assert.rejects(promoteSiteV1({ ...request, adopt: [] }), /no publication wrote/i);
  for (const dryRun of [true, false]) {
    await assert.rejects(promoteSiteV1({ ...request, dryRun, adopt: [{ ...grant, sha256: "0".repeat(64) }] }), /digest|changed/i);
    await assert.rejects(promoteSiteV1({ ...request, dryRun, adopt: [grant, grant] }), /duplicate/i);
    await assert.rejects(promoteSiteV1({ ...request, dryRun, adopt: [{ ...grant, path: "CNAME" }] }), /protected|invalid/i);
    await assert.rejects(promoteSiteV1({ ...request, dryRun, adopt: [{ ...grant, path: "r/123456789abc/file" }] }), /immutable|invalid/i);
    await assert.rejects(promoteSiteV1({ ...request, dryRun, adopt: [{ ...grant, path: "R/123456789abc/file" }] }), /immutable|invalid/i);
    await assert.rejects(promoteSiteV1({ ...request, dryRun, adopt: [grant, { ...grant, path: "untouched.txt" }] }), /unused/i);
  }
  await withStaticSitePublicationLockV1(destination, async () => {
    await assert.rejects(promoteSiteV1({ ...request, dryRun: true }), /already running/i);
  });
  const plan = await promoteSiteV1({ ...request, dryRun: true });
  assert.ok(plan.written.includes(path));
  await writeFile(join(destination, path), "changed after plan");
  await assert.rejects(promoteSiteV1(request), /digest changed/i);
  await writeFile(join(destination, path), adoption.before);
  assert.equal(await readFile(join(destination, path), "utf8"), adoption.before);
  const controller = new AbortController();
  await assert.rejects(promoteSiteV1({ ...request, signal: controller.signal, progress: () => controller.abort() }));
  assert.equal(await readFile(join(destination, path), "utf8"), adoption.before);
  const cliDestination = join(dirname(destination), "cli-adoption");
  await tree(cliDestination, { [path]: adoption.before });
  execFileSync("repo", ["tools", "exec", "--light", "bun", "--", join(import.meta.dir, "../📜️script.ts"), "promote", "--candidate", candidate, "--receipt-sha256", request.receiptSha256, "--destination", cliDestination, "--adopt", `${path}=${grant.sha256}`], { cwd: process.cwd(), env: process.env });
  assert.equal(await readFile(join(cliDestination, path), "utf8"), adoption.after);
  await promoteSiteV1(request);
  assert.equal(await readFile(join(destination, path), "utf8"), adoption.after);
  assert.equal(await readFile(join(destination, "untouched.txt"), "utf8"), "keep");
  assert.equal(await readFile(join(destination, "CNAME"), "utf8"), fixture.destination.CNAME);
  await assert.rejects(promoteSiteV1(request), /owned|unused/i);
  await writeFile(join(destination, path), "local edit");
  await assert.rejects(promoteSiteV1({ ...request, adopt: [{ path, sha256: digest("local edit") }] }), /owned|locally edited/i);
}));

test("an explicit digest adopts identical unmanaged candidate bytes without replacing them", () => studio(async ({ destination }) => {
  const candidate = join(dirname(destination), "candidate"), path = adoption.path;
  const digest = (value: string) => createHash("sha256").update(value).digest("hex");
  const file = {path, bytes:Buffer.byteLength(adoption.after), sha256:digest(adoption.after)};
  const receipt = JSON.stringify({version:1, files:[file]});
  await tree(candidate, {[path]:adoption.after, [SITE_MANIFEST]:receipt});
  await writeFile(join(destination,path),adoption.after);
  const targetReceipt = join(destination, SITE_MANIFEST);
  const request = {candidate, destination, receiptSha256:digest(receipt)};
  const unchanged = await promoteSiteV1(request);
  assert.deepEqual(unchanged.unchanged,[path]);
  await assert.rejects(readFile(targetReceipt),{code:"ENOENT"});

  const grant = {path,sha256:file.sha256};
  const dryRun = await promoteSiteV1({...request,adopt:[grant],dryRun:true});
  await assert.rejects(promoteSiteV1({...request, adopt:[{path,sha256:adoption.sha256}]}), /digest changed/i);
  assert.deepEqual(dryRun.written,[]);
  assert.deepEqual(dryRun.unchanged,[path]);
  await assert.rejects(readFile(targetReceipt),{code:"ENOENT"});

  const result = await promoteSiteV1({...request,adopt:[grant],progress:()=>assert.fail("adoption must not rewrite matching bytes")});
  assert.deepEqual(result.written,[]);
  assert.deepEqual(JSON.parse(await readFile(targetReceipt,"utf8")).files,[file]);
  assert.equal(await readFile(join(destination,path),"utf8"),adoption.after);
  assert.equal(await readFile(join(destination,"CNAME"),"utf8"),fixture.destination.CNAME);
  await assert.rejects(promoteSiteV1({...request,adopt:[grant]}), /owned/i);
}));

test("promotion CLI requires a pinned receipt", () => {
  const pin = "a".repeat(64);
  const args = ["--candidate", "scratch", "--receipt-sha256", pin, "--destination", "pages", "--dry-run"];
  assert.deepEqual(parseSitePromoteArgsV1(args), { candidate: "scratch", receiptSha256: pin, destination: "pages", dryRun: true });
  const oracle = yargsParser(args);
  assert.equal(oracle["receipt-sha256"], pin);
  assert.equal(oracle.candidate, "scratch");
  const repeated = [...args, "--adopt", `one=${pin}`, `--adopt=two=${pin}`];
  assert.deepEqual(parseSitePromoteArgsV1(repeated).adopt, [{ path: "one", sha256: pin }, { path: "two", sha256: pin }]);
  assert.throws(() => parseSitePromoteArgsV1([...repeated, "--adopt", `one=${pin}`]), /duplicate/i);
  assert.throws(() => parseSitePromoteArgsV1([...args, "--adopt", "../one=" + pin]));
  assert.throws(() => parseSitePromoteArgsV1(["--candidate", "scratch", "--receipt-sha256", "bad", "--destination", "pages"]));
});


test("promotion retains deployed assets and refuses foreign edits and host budget violations", () => studio(async ({ build, data, destination }) => {
  const candidate = join(dirname(destination), "candidate");
  const declaration = { ...site, releaseAssets: true };
  const publish = (target: string) => publishSiteV1({ buildOutput: build, siteRoot: data, destination: target, site: declaration });
  const previous = await publish(destination);
  await writeFile(join(build, "🧶️bundles/boot.js"), "export const next = true;");
  const current = await publish(candidate);
  const pin = createHash("sha256").update(await readFile(join(candidate, SITE_MANIFEST))).digest("hex");
  await assert.rejects(promoteSiteV1({ candidate, receiptSha256: pin, destination, limits: { maxFileBytes: 1, maxTotalBytes: 1 } }), /budget/i);
  const before = await readFile(join(destination, SITE_MANIFEST));
  const originalIndex = await readFile(join(destination, "index.html"));
  await writeFile(join(destination, "index.html"), "local edit");
  await assert.rejects(promoteSiteV1({ candidate, receiptSha256: pin, destination }), /locally edited/i);
  assert.deepEqual(await readFile(join(destination, SITE_MANIFEST)), before);
  await writeFile(join(destination, "index.html"), originalIndex);
  await promoteSiteV1({ candidate, receiptSha256: pin, destination, deployedRelease: previous.release });
  assert.equal(await readFile(join(destination, "r", previous.release!, "🧶️bundles/boot.js"), "utf8"), fixture.build["🧶️bundles/boot.js"]);
  assert.equal(await readFile(join(destination, "r", current.release!, "🧶️bundles/boot.js"), "utf8"), "export const next = true;");
}));

test("promotion receipt and arguments follow the schema and reject linked files", () => studio(async ({ build, data, destination }) => {
  const candidate = join(dirname(destination), "candidate");
  await publishSiteV1({ buildOutput: build, siteRoot: data, destination: candidate, site: { ...site, releaseAssets: true } });
  const bytes = await readFile(join(candidate, SITE_MANIFEST));
  const pin = createHash("sha256").update(bytes).digest("hex");
  const validate = new Ajv({ strict: false }).compile({ ...schema.$defs.SitePromotionV1, $defs: schema.$defs });
  assert.equal(validate({ candidate, receiptSha256: pin, destination }), true);
  assert.equal(validate({ candidate, receiptSha256: "bad", destination }), false);
  const view = await readSitePromotionCandidateV1(candidate, pin);
  const victim = join(candidate, view.files.find(file => file.path.startsWith(`r/${view.release}/`))!.path);
  await rm(victim);
  await symlink(join(destination, "CNAME"), victim);
  await assert.rejects(promoteSiteV1({ candidate, receiptSha256: pin, destination }), /something else/i);
  await writeFile(join(candidate, SITE_MANIFEST), Buffer.concat([bytes, Buffer.from(" ")]));
  await assert.rejects(readSitePromotionCandidateV1(candidate, pin), /receipt digest/i);
}));


test("publication excludes only the root build marker", () => studio(async ({ build, data, destination }) => {
  const declaration = { ...site, budgetBytes: staticLocal.budgetBytes, staticLocalStorage: true };
  await tree(build, { ".semio-artifact.json": "private-one", "nested/.semio-artifact.json": "nested" });
  const first = await publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: declaration });
  const receipt = JSON.parse(await readFile(join(destination, SITE_MANIFEST), "utf8"));
  const paths = receipt.files.map((file: { path: string }) => file.path);
  assert.equal(paths.includes(".semio-artifact.json"), false);
  assert.ok(paths.includes("nested/.semio-artifact.json"));
  assert.equal(await readFile(join(destination, "CNAME"), "utf8"), fixture.destination.CNAME);
  await writeFile(join(build, ".semio-artifact.json"), "private-two");
  const second = await publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: declaration });
  assert.deepEqual(second.files, first.files);
  assert.deepEqual(second.written, []);
}));

test("the static-local Pages receipt binds the Vite source witness bytes", () => studio(async ({ build, data, destination }) => {
  const name = ".semio-vite-sources.json";
  const witness = JSON.stringify({ version: 2, owner: "os-dev:block2d:react", inputs: [], outputs: [], startup: [] });
  await tree(build, { [name]: witness });
  await publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: { ...site, budgetBytes: staticLocal.budgetBytes, staticLocalStorage: true } });
  assert.equal(await readFile(join(destination, name), "utf8"), witness);
  const receipt = JSON.parse(await readFile(join(destination, SITE_MANIFEST), "utf8"));
  assert.deepEqual(receipt.files.find((row: { path: string }) => row.path === name), {
    path: name, bytes: Buffer.byteLength(witness), sha256: createHash("sha256").update(witness).digest("hex"),
  });
}));

test("a pinned static-local candidate promotes the exact tested bytes", () => studio(async ({ build, data, destination }) => {
  const candidate = join(dirname(destination), "accepted");
  const declaration = { ...site, budgetBytes: staticLocal.budgetBytes, staticLocalStorage: true };
  const published = await publishSiteV1({ buildOutput: build, siteRoot: data, destination: candidate, site: declaration });
  const receipt = await readFile(join(candidate, SITE_MANIFEST));
  const receiptSha256 = createHash("sha256").update(receipt).digest("hex");
  const dryRun = await promoteSiteV1({ candidate, receiptSha256, destination, dryRun: true });
  assert.deepEqual(dryRun.written, published.written);
  await assert.rejects(readFile(join(destination, "semio-boot.js")), { code: "ENOENT" });
  const promoted = await promoteSiteV1({ candidate, receiptSha256, destination });
  assert.deepEqual(promoted.files, published.files);
  for (const { path } of promoted.files) assert.deepEqual(await readFile(join(destination, path)), await readFile(join(candidate, path)));
  assert.deepEqual(await readFile(join(destination, SITE_MANIFEST)), receipt);
  assert.equal(await readFile(join(destination, "CNAME"), "utf8"), fixture.destination.CNAME);
}));

test("a static local BIM publication installs browser routes", () => studio(async ({ build, data, destination }) => {
  const declaration = { ...site, budgetBytes: staticLocal.budgetBytes, editors: [{ ...site.editors[0]!, variant: staticLocal.variant }], staticLocalStorage: true };
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "static-local" });
  assert.equal(validate(declaration), true);
  assert.equal(validate({ ...declaration, releaseAssets: true }), false);
  await writeFile(join(build, staticLocal.worker), "globalThis.workerLoaded = true;");
  const descriptor = MODULE_PLUGIN_ROUTE.slice(1) + "/neutral/🔣️.json";
  await tree(build, { [descriptor]: JSON.stringify({ contributions: { ioEntries: [fixture.descriptorIoAdmission.stale] } }) });
  await assert.rejects(publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: declaration }),
    (error: Error) => error.message.includes(descriptor) && /IO contract fields do not match/u.test(error.message));
  await assert.rejects(readFile(join(destination, SITE_MANIFEST)), { code: "ENOENT" });
  await rm(join(build, dirname(descriptor)), { recursive: true });
  await publishSiteV1({ buildOutput: build, siteRoot: data, destination, site: declaration });
  const html = await readFile(join(destination, "index.html"), "utf8");
  const { window } = new JSDOM(html, { url: "https://pages.example/", runScripts: "outside-only" });
  assert.equal(window.document.querySelector("[role=status]") !== null, true);
  assert.equal(readEmbeddedSiteV1(window.document)?.current, staticLocal.variant);
  assert.equal(window.document.querySelector('script[src="/semio-boot.js"]') !== null, true);
  const manifest = JSON.parse(await readFile(join(destination, "semio-site.json"), "utf8"));
  assert.equal(manifest.documentStorage, undefined);
  assert.deepEqual(manifest.entries, ["/%F0%9F%A7%B6%EF%B8%8Fbundles/boot.js"]);
  const script = await readFile(join(destination, "🧶️bundles/boot.js"), "utf8");
  const worker = await readFile(join(destination, staticLocal.worker), "utf8");
  assert.ok(script.includes("/semio-backbone") && worker.includes("/semio-backbone"));
  let network = 0;
  Object.assign(window, { Request, Response, fetch: async () => { network++; return new Response(null, { status: 418 }); } });
  window.eval(script.replace(/export\s*\{\s*\};?/u, ""));
  assert.equal((await window.fetch("/semio-backbone")).status, 400);
  assert.equal((await window.fetch(staticLocal.blob, { method: "PUT" })).status, 422);
  assert.equal((await window.fetch(staticLocal.backbone)).status, 500);
  assert.equal((await window.fetch("https://other.example/semio-backbone")).status, 418);
  assert.equal(network, 1);
  const workerWindow = new JSDOM("", { url: "https://pages.example/", runScripts: "outside-only" }).window;
  Object.assign(workerWindow, { Request, Response, fetch: async () => new Response(null, { status: 418 }) });
  workerWindow.eval(worker);
  assert.equal((await workerWindow.fetch("/semio-backbone")).status, 400);
  workerWindow.close();
  window.close();
}));


test("publication resolves relative site references and rejects external or missing targets", () => studio(async ({ build, data, destination }) => {
  const shell = await readFile(join(build, "index.html"), "utf8");
  const publish = () => publishSiteV1({ buildOutput: build, siteRoot: data, destination, site });
  await writeFile(join(build, "index.html"), shell.replace("/%F0%9F%A7%B6%EF%B8%8Fbundles/shell.css", "./%F0%9F%A7%B6%EF%B8%8Fbundles/shell.css"));
  await publish();
  const page = await readFile(join(destination, site.editors[0]!.variant, "index.html"), "utf8");
  assert.ok(page.includes('href="/%F0%9F%A7%B6%EF%B8%8Fbundles/shell.css"'));
  await writeFile(join(build, "index.html"), shell.replace("/%F0%9F%A7%B6%EF%B8%8Fbundles/shell.css", "missing.css"));
  await assert.rejects(publish(), /does not hold/);
  await writeFile(join(build, "index.html"), shell.replace("/%F0%9F%A7%B6%EF%B8%8Fbundles/shell.css", "https://outside.example/shell.css"));
  await assert.rejects(publish(), /outside the site/);
}));

test("the Draw contribution publishes and promotes its declared editor", () => studio(async ({ build, destination }) => {
  const workspace = join(import.meta.dir, "../../../../../../..");
  const expected = JSON.parse(await readFile(join(import.meta.dir, "draw.json"), "utf8"));
  const contribution = parseDevContribution(JSON.parse(await readFile(join(workspace, expected.contribution), "utf8")));
  assert.equal(contribution.site, expected.site);
  const siteFile = join(workspace, expected.site);
  const draw: PlaygroundSiteV1 = JSON.parse(await readFile(siteFile, "utf8"));
  const validate = new Ajv({ strict: false }).compile({ ...schema, $id: "draw-site-test" });
  assert.equal(validate(draw), true, JSON.stringify(validate.errors));
  assert.deepEqual(draw.editors.map(editor => editor.variant), [expected.variant]);
  assert.equal(draw.editors[0]!.example, undefined);
  const candidate = join(dirname(destination), "draw-candidate");
  const published = await publishSiteV1({ buildOutput: build, siteRoot: dirname(siteFile), site: draw, destination: candidate });
  const receipt = await readFile(join(candidate, SITE_MANIFEST));
  const receiptSha256 = createHash("sha256").update(receipt).digest("hex");
  const dryRun = await promoteSiteV1({ candidate, receiptSha256, destination, dryRun: true });
  assert.deepEqual(dryRun.files, published.files);
  const promoted = await promoteSiteV1({ candidate, receiptSha256, destination });
  for (const { path } of promoted.files) assert.deepEqual(await readFile(join(destination, path)), await readFile(join(candidate, path)));
  const { window } = new JSDOM(await readFile(join(destination, "index.html"), "utf8"));
  assert.equal(window.document.title, expected.title);
  assert.equal(readEmbeddedSiteV1(window.document)?.current, expected.variant);
  window.close();
}));
