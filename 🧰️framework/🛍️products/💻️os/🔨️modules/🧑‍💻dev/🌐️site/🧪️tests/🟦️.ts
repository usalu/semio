import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { gunzipSync, gzipSync } from "node:zlib";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "bun:test";
import Ajv from "ajv";
import axe from "axe-core";
import { computeAccessibleName } from "dom-accessibility-api";
import { JSDOM } from "jsdom";
import { parse, type DefaultTreeAdapterMap } from "parse5";
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import yargsParser from "yargs-parser";
import { semioHostHtmlString } from "../../../../../../🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🌐️site-html/🟦️.ts";
import { applyUiPreferencesConfigMutation } from "../../../../../../🔨️modules/🎚️config/🧬️schema/🧬️mutations/🟦️.ts";
import { OsShellConfig } from "../../../../../../🔨️modules/🖥️platform/🟦️.ts";
import { packStaticSite } from "../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { RUNTIME_BASE_META, runtimeBasePath } from "../../../../../../🔨️modules/🖼️assets/🌐️published-page/🟦️.ts";
import { parseDevContribution } from "../../🧩️contribution/🧬️schema/🟦️.ts";
import { renderEditorPageV1, renderStartPageV1, type PlaygroundSiteV1 } from "../📄️pages/🟦️.ts";
import { firstDownloadBytesV1, listBuildOutputV1, parseSitePublishArgsV1, publishSiteV1, SITE_MANIFEST } from "../📤️publication/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { readEmbeddedSiteV1, selectPlaygroundVariantV1, siteExampleV1, siteNavigationV1, type EmbeddedSiteV1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

const site = fixture.site as PlaygroundSiteV1;

async function tree(root: string, files: Record<string, string>): Promise<void> {
  for (const [path, content] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), content);
  }
}

async function studio(run: (paths: { build: string; data: string; destination: string }) => Promise<void>): Promise<void> {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "site-"));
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

test("a publication is refused before anything is written", () => studio(async ({ build, data, destination }) => {
  const publish = (request: Partial<Parameters<typeof publishSiteV1>[0]> = {}) => publishSiteV1({ buildOutput: build, siteRoot: data, site, destination, ...request });
  await assert.rejects(publish({ limits: { maxFileBytes: 3, maxTotalBytes: 100000 } }), /over 3 bytes/);
  await assert.rejects(publish({ site: { ...site, budgetBytes: 10 } }), /budget/);
  await assert.rejects(publish({ destination: join(build, "inside") }), /contain/);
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
  assert.deepEqual((await readdir(dirname(build))).sort(), ["build", "data", "destination"]);
  await rm(join(build, name));
  const later = await publishSiteV1({ buildOutput: build, siteRoot: data, site, destination });
  assert.ok(parts.every((path) => later.removed.includes(path)));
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
  for (const forwarded of [["--destination", "/a b/✏️site", "--dry-run"], ["--destination=/a b/✏️site", "--dry-run"]]) {
    const parsedArgs = yargsParser(forwarded, { configuration: { "parse-numbers": false, "camel-case-expansion": false } });
    const full = interpolate(command, { __unparsed__: forwarded, parsedArgs, unknownOptions: {} }, true);
    const received = JSON.parse(execFileSync("/bin/sh", ["-c", full], { encoding: "utf8" }));
    assert.deepEqual(parseSitePublishArgsV1(received), { build: "out", contribution: "a.json", variants: ["a", "b"], destination: "/a b/✏️site", dryRun: true }, full);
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
}));

test("the build-site target publishes a covering distribution of one contribution's playgrounds", async () => {
  const workspace = join(import.meta.dir, "../../../../../../..");
  const { cacheInternals } = await import("../../../../../🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs");
  const row = (variant: string, engines: string[] = []) => ({ variant, cratePath: "owners/component", pluginId: "neutral", devContribution: "owners/dev.json", engines });
  const targets = cacheInternals.pluginSiteTargetsForCrate("owners/component", [row("alpha"), row("beta-2d", ["engine"])], "staging", workspace);
  assert.deepEqual(targets["build-site"].dependsOn, ["@semio-tech/framework-os-dev:build-beta-2d-react"]);
  assert.match(targets["build-site"].options.command, /🌐️site\/📜️script\.ts" publish --build "\.cache\/b\/p\/m\/vite\/release\/[0-9a-f]{16}\/out" --contribution "owners\/dev\.json" --variants alpha,beta-2d$/u);
  assert.match(targets["build-site"].configurations.prototype.command, /vite\/prototype\//u);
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

test("a publication ships the files its plugins declare and refuses other bytes", () => studio(async ({ build, data, destination }) => {
  const name = "🧰️framework/🔨️modules/🖼️assets/🔤️fonts/a/🔤️outline.ttf", assets = join(data, "workspace"), body = "font bytes";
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
