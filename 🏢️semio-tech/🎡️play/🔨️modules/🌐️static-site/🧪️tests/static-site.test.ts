/** 🧪️ The exported folder is complete, answers like a static host and is refused when it refers to another host. */
import {expect, test} from "bun:test";
import {sha256} from "@noble/hashes/sha2.js";
import {relative as portableRelative} from "pathe";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {get} from "node:http";
import {gunzipSync} from "fflate";
import {exportStaticSite, serveStaticSite, staticSiteChannelFindings, staticSiteDescriptorFindings, staticSiteFindings} from "../🟦️.ts";
import {startup} from "../🗄️browser-storage/release.mjs";
import patterns from "../🗄️browser-storage/startup.json";
import law from "./🧫️fixtures/🔣️.json";

const write = (root: string, name: string, text: string): void => {mkdirSync(dirname(join(root, name)), {recursive: true}); writeFileSync(join(root, name), text);};

/** 📥️ Bytes that arrive before an answer ends or breaks, without the retries of fetch. */
const received = (url: string): Promise<number> => new Promise(done => get(url, {agent: false}, response => {
  let bytes = 0;
  response.on("data", chunk => bytes += chunk.length).on("error", () => done(bytes)).on("close", () => done(bytes));
}).on("error", () => done(0)));

test("export and serve", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    expect(staticSiteFindings(site)).toEqual([]);
    const {server, url} = await serveStaticSite(site);
    try {
      for (const row of law.requests) {
        const response = await fetch(url + row.path);
        expect([row.path, response.status, response.headers.get("content-type")]).toEqual([row.path, row.status, row.type]);
        expect(response.headers.get("cross-origin-embedder-policy")).toBeNull();
      }
      const page = await (await fetch(url)).text();
      expect(page).toContain(law.title);
      expect(page).toContain("/storage-worker.js");
      expect(page).toContain("<html><head>");
      write(distribution, "🧶️bundles/app.js", "export const a = 2;\n");
      const next = join(root, "next");
      await exportStaticSite(distribution, next, "energy", [], site, []);
      const trees = (folder: string): string[] => JSON.parse(readFileSync(join(folder, "release.json"), "utf8")).trees;
      for (const tree of trees(site)) expect(existsSync(join(next, tree.slice(1, -1)))).toBe(true);
      expect(trees(next)).not.toEqual(trees(site));
      await fetch(url + "__break?part=storage-worker");
      expect(await received(url + "storage-worker.js")).toBeLessThan(statSync(join(site, "storage-worker.js")).size);
      expect((await fetch(url + "storage-worker.js")).status).toBe(200);
    } finally {server.close();}
    const releasePath = join(site, "release.json"), release = JSON.parse(readFileSync(releasePath, "utf8"));
    release.trees.push(law.missingReleaseTree);
    writeFileSync(releasePath, JSON.stringify(release));
    expect(staticSiteFindings(site)).toContain(`missing release tree ${law.missingReleaseTree}`);
    write(site, law.foreign.file, law.foreign.text);
    expect(staticSiteFindings(site).length).toBeGreaterThan(0);
    await expect(exportStaticSite(distribution, site, "energy", [], undefined, [])).rejects.toThrow("not empty");
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the declared startup files are prefetched and deferred files remain available", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-startup-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const {patterns, eager, deferred, contents} = law.startupSelection;
    for (const file of [eager, deferred]) write(distribution, file, contents);
    const exported = await exportStaticSite(distribution, site, "energy", [], undefined, patterns);
    const release = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
    const bundles = release.trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const page = readFileSync(join(site, "index.html"), "utf8");
    expect(exported.firstVisit).toBeGreaterThan(0);
    expect(page).toContain(`${bundles}startup.js`);
    expect(page).not.toContain(`${bundles}optional.js`);
    expect(readFileSync(join(site, bundles.slice(1), "optional.js"), "utf8")).toBe(contents);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the site scrubs Windows paths in text, strings and file URLs", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-paths-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const {source, name, module, expected} = law.sourcePaths;
    const literal = (text: string): string[] => JSON.parse(text.slice(text.indexOf("["), text.lastIndexOf("]") + 1));
    const reference = literal(module).map(path => portableRelative(source, path.startsWith("file:") ? decodeURIComponent(new URL(path).pathname).slice(1) : path));
    expect(reference).toEqual(expected);
    write(distribution, name, module);
    await exportStaticSite(distribution, site, "energy", [source], undefined, []);
    const {trees} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
    const bundles = trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const built = readFileSync(join(site, bundles.slice(1), name.split("/").at(-1)!), "utf8");
    expect(literal(built)).toEqual(reference);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the exporter retains the typesetting font when a core contains a split marker", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-fonts-"));
  const fixture = law.typesettingCore, fonts = "🪞️vendor/🔤️guestslim-typst-fonts.bin", plugin = "🔌️plugin-modules";
  try {
    for (const {marker, retainsFont} of fixture.cases) {
      const distribution = join(root, marker, "dist"), site = join(root, marker, "site");
      for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
      const core = `${"a".repeat(fixture.prefixBytes)}${marker}`;
      write(distribution, `${plugin}/example/example.core.wasm`, core);
      write(distribution, `${plugin}/example/example.js`, fixture.loader);
      write(distribution, `${plugin}/${fonts}`, fixture.font);
      await exportStaticSite(distribution, site, "energy", [], undefined, []);
      const {trees} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
      const tree = join(site, trees.find((tree: string) => tree.startsWith(`/${plugin}.`)).slice(1));
      const unpacked = Buffer.from(gunzipSync(readFileSync(join(tree, "example/example.core.wasm.gz.bin"))));
      expect(unpacked.toString()).toBe(core);
      expect(unpacked.includes("typst")).toBe(retainsFont);
      expect(readFileSync(join(tree, fonts)).equals(Buffer.from(fixture.font))).toBe(retainsFont);
    }
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the Energy startup prefetch leaves the optional weather engine to its activation", () => {
  const {energy, weather, weatherDescriptor} = law.weatherStartup;
  const files = new Map([energy, weather, weatherDescriptor].map(file => [file, Buffer.from(file)]));
  const chosen = startup(files, patterns, () => 1).map((row: {path: string}) => row.path);
  expect(chosen).toEqual([`/${energy}`]);
});

test("an interface and a component of different app channel versions are refused", () => {
  for (const row of law.channel.cases) {
    const root = mkdtempSync(join(tmpdir(), "static-site-channel-"));
    try {
      write(join(root, "source"), "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts", law.channel.constant);
      mkdirSync(join(root, "bundle"));
      for (const [name, value] of Object.entries(row.descriptors)) write(join(root, "bundle"), name, JSON.stringify(value));
      expect([row.name, staticSiteChannelFindings(join(root, "bundle"), join(root, "source")).length > 0]).toEqual([row.name, row.refused]);
    } finally {rmSync(root, {recursive: true, force: true});}
  }
});

test("the release digest identifies the staged bytes before publication", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-digest-"));
  const site = join(root, "site"), distribution = join(root, "dist");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const example = law.releaseDigest;
    write(distribution, `🔌️plugin-modules/${example.file}`, example.original);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    const releasePath = join(site, "release.json"), release = JSON.parse(readFileSync(releasePath, "utf8"));
    const path = release.trees[0] + example.file;
    const digest = sha256(new TextEncoder().encode(example.original));
    expect(Buffer.from(digest.subarray(0, 8)).toString("hex")).toBe(example.digest);
    release.large[path] = example.digest;
    writeFileSync(releasePath, JSON.stringify(release));
    write(site, path.slice(1), example.original);
    expect(staticSiteFindings(site)).toEqual([]);
    write(site, path.slice(1), example.altered);
    expect(staticSiteFindings(site)).toContain(`release digest mismatch ${path}`);
    release.large[path] = example.malformed;
    writeFileSync(releasePath, JSON.stringify(release));
    expect(staticSiteFindings(site)).toContain(`invalid release digest ${path}`);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the release tree identifies a missing small browser module", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-small-file-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    const {trees, large} = JSON.parse(readFileSync(join(site, "release.json"), "utf8"));
    const bundles = trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const path = `${bundles}${law.releaseDigest.smallBrowserModule}`;
    expect(large[path]).toBeUndefined();
    rmSync(join(site, path.slice(1)));
    expect(staticSiteFindings(site)).toContain(`release tree digest mismatch ${bundles}`);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the release manifest covers the entry tree and its large files", async () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-release-coverage-")), distribution = join(root, "dist"), site = join(root, "site");
  try {
    for (const [name, text] of Object.entries(law.distribution)) write(distribution, name, text);
    const example = law.releaseDigest.largeFile, body = example.text.repeat(example.repeat);
    write(distribution, example.path, body);
    await exportStaticSite(distribution, site, "energy", [], undefined, []);
    const releasePath = join(site, "release.json"), release = JSON.parse(readFileSync(releasePath, "utf8"));
    const entry = release.trees.find((tree: string) => tree.startsWith("/🧶️bundles."));
    const path = Object.keys(release.large).find(path => path.endsWith(`/${example.path.split("/").at(-1)}`))!;
    expect(release.large[path]).toBe(Buffer.from(sha256(new TextEncoder().encode(body)).subarray(0, 8)).toString("hex"));
    writeFileSync(releasePath, JSON.stringify({...release, trees: release.trees.filter((tree: string) => tree !== entry)}));
    const withoutEntry = staticSiteFindings(site);
    delete release.large[path];
    writeFileSync(releasePath, JSON.stringify(release));
    expect({withoutEntry, withoutLarge: staticSiteFindings(site)}).toEqual({withoutEntry: [`unlisted release entry ${entry}app.js`], withoutLarge: [`missing release digest ${path}`]});
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("a site with another descriptor than its component's, or one lacking an action, is refused", () => {
  for (const row of law.descriptor.cases) {
    const root = mkdtempSync(join(tmpdir(), "static-site-descriptor-"));
    try {
      write(join(root, "component"), "🔣️.json", row.component);
      mkdirSync(join(root, "bundle"));
      if (row.site !== null) write(join(root, "bundle"), "🔌️plugin-modules/🏬️energy/🔣️.json", row.site);
      expect([row.name, staticSiteDescriptorFindings(join(root, "bundle"), [join(root, "component")], law.descriptor.primary, law.descriptor.required).length > 0]).toEqual([row.name, row.refused]);
    } finally {rmSync(root, {recursive: true, force: true});}
  }
});

test("each shipped component must have its own matching descriptor", () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-descriptors-"));
  try {
    const {primary, required, cases, weather} = law.descriptor;
    const bundle = join(root, "bundle"), energySource = join(root, "energy"), weatherSource = join(root, "weather");
    const energyName = "🔌️plugin-modules/🔋️energy/🔣️.json", weatherName = "🔌️plugin-modules/🔢️binary/🔣️.json";
    write(energySource, "🔣️.json", cases[0].component);
    write(weatherSource, "🔣️.json", JSON.stringify(weather));
    write(bundle, energyName, cases[0].component);
    write(bundle, weatherName, JSON.stringify(weather));
    expect(staticSiteDescriptorFindings(bundle, [energySource, weatherSource], primary, required)).toEqual([]);
    expect(staticSiteDescriptorFindings(bundle, [energySource], primary, required)).toContain(`no descriptor source for ${weather.manifest.pluginId}`);
    write(bundle, weatherName, JSON.stringify({...weather, packageId: "semio:other"}));
    expect(staticSiteDescriptorFindings(bundle, [energySource, weatherSource], primary, required)).toContain(`${weatherName} is not the component's own`);
    rmSync(join(bundle, weatherName));
    expect(staticSiteDescriptorFindings(bundle, [energySource, weatherSource], primary, required)).toContain(`missing component descriptor ${weather.manifest.pluginId}`);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("an installed release verifies active descriptors without reopening previous release contracts", () => {
  const root = mkdtempSync(join(tmpdir(), "static-site-active-descriptors-"));
  try {
    const {primary, required, cases, activeTree, previousTree, previousChannelVersion} = law.descriptor;
    const site = join(root, "site"), component = join(root, "component"), interfaceSource = join(root, "source"), active = cases[0].component;
    const previous = {...JSON.parse(active), executionProtocol: {appChannelVersion: previousChannelVersion}};
    write(component, "🔣️.json", active);
    write(interfaceSource, "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts", law.channel.constant);
    write(site, "release.json", JSON.stringify({trees: [activeTree]}));
    write(site, `${activeTree.slice(1)}🔋️energy/🔣️.json`, active);
    write(site, `${previousTree.slice(1)}🔋️energy/🔣️.json`, JSON.stringify(previous));
    expect(staticSiteDescriptorFindings(site, [component], primary, required)).toEqual([]);
    expect(staticSiteChannelFindings(site, interfaceSource)).toEqual([]);
  } finally {rmSync(root, {recursive: true, force: true});}
});
