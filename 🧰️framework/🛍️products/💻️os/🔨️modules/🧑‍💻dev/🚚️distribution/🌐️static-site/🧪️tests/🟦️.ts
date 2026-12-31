import { afterAll, expect, test } from "bun:test";
import Ajv from "ajv";
import { parse } from "parse5";
import picomatch from "picomatch";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { gzipSync } from "node:zlib";
import { dirname, join, relative } from "node:path";
import { admitStaticSiteV1, publishStaticSite, recoverStaticSite, staticSiteFindings, staticSiteHtml, staticSiteNotFoundHtml, staticSiteOmits } from "../🟦️.ts";
import { assertStaticSiteInstallationPathsV1, installPreparedStaticSiteV1, prepareStaticSiteInstallationV1 } from "../📤️installation/🟦️.ts";
import { verifyStaticSiteInputs } from "../🎛️sites/🟦️.ts";
import { packStaticSite } from "../📦️pack/🟦️.ts";
import { holdStaticSite } from "../🗄️host/🟦️.ts";
import { scriptProcessServiceCountV1 } from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import rules from "../📏️rules/🔣️.json" with { type: "json" };
import sites from "../🎛️sites/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import formsPages from "./🧫️fixtures/forms-pages.json" with { type: "json" };
import sourceOffer from "../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/📇️source-offer/🔣️.json" with { type: "json" };
import rasterPages from "./🧫️fixtures/raster-pages.json" with { type: "json" };

import releaseAdmission from "./🧫️fixtures/release-admission.json" with { type: "json" };
import requiredPublication from "./🧫️fixtures/required-publication.json" with { type: "json" };

const work = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "s-"));
afterAll(() => rmSync(work, { recursive: true, force: true }));
type Files = Record<string, string | { repeat: number }>;
const write = (root: string, files: Files) => { mkdirSync(root, { recursive: true }); for (const [path, content] of Object.entries(files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), typeof content === "string" ? content : "x".repeat(content.repeat)); } };
const listing = (root: string, at = root): string[] => readdirSync(at, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? listing(root, join(at, entry.name)) : [relative(root, join(at, entry.name)).replaceAll("\\", "/")]).sort();
const image = new Uint8Array([137, 80, 78, 71]);
type Node = { nodeName: string; attrs?: { name: string; value: string }[]; childNodes?: Node[]; value?: string };
const elements = (node: Node): Node[] => [node, ...(node.childNodes ?? []).flatMap(elements)];
const get = (node: Node, name: string) => node.attrs?.find(row => row.name === name)?.value;

test("the Forms Pages host serves its bilingual editor and engines", () => {
  const site = (sites as Readonly<Record<string, import("../🟦️.ts").StaticSite>>)[formsPages.id]!;
  expect(site.panes).toEqual(formsPages.panes);
  expect(site.engines).toEqual(formsPages.engines);
  expect(Object.keys(site.title)).toEqual(formsPages.languages);
  expect(Object.values(site.title)).toEqual(formsPages.titles);
  const document = elements(parse(staticSiteHtml(fixture.index, site)) as unknown as Node);
  expect(get(document.find(node => get(node, "rel") === "canonical")!, "href")).toBe(`https://${formsPages.host}/`);
});

test("Forms Pages requires a complete browser component before packing", async () => {
  const site: import("../🟦️.ts").StaticSite = sites.forms;
  const ajv = new Ajv({ strict: true }).addSchema(schema);
  expect(ajv.validate(`${schema.$id}#/definitions/Site`, site), ajv.errorsText()).toBe(true);
  const root = join(work, "forms-build");
  const bundle = (name: string) => `${formsPages.bundle}/${name}`;
  const files = [formsPages.entry, ...formsPages.metadata.map(bundle), ...formsPages.cores.map(name => bundle(`${name}.gz.bin`))];
  write(root, Object.fromEntries(files.map(path => [path, "fixture"])));
  await expect(verifyStaticSiteInputs(root, site.requiredFiles)).resolves.toBeUndefined();
  for (const core of formsPages.cores) {
    const raw = bundle(core), compressed = `${raw}.gz.bin`;
    rmSync(join(root, compressed));
    await expect(verifyStaticSiteInputs(root, site.requiredFiles)).rejects.toThrow(raw);
    write(root, { [raw]: "fixture" });
    await expect(verifyStaticSiteInputs(root, site.requiredFiles)).resolves.toBeUndefined();
  }
  for (const path of [formsPages.entry, ...formsPages.metadata.map(bundle)]) {
    write(root, { [path]: "" });
    await expect(verifyStaticSiteInputs(root, site.requiredFiles)).rejects.toThrow(path);
    write(root, { [path]: "fixture" });
  }
});

test("Forms Pages omission rules apply inside its release directory", async () => {
  const site: import("../🟦️.ts").StaticSite = sites.forms;
  const source = join(work, "forms-versioned-build"), target = join(work, "forms-versioned-checkout");
  const { id, kept, omitted, entry } = formsPages.release;
  const path = (asset: string) => `r/${id}/${asset}`;
  const component = Object.fromEntries([...formsPages.metadata, ...formsPages.cores].map(file => [path(`${formsPages.bundle}/${file}`), "{}"]));
  write(target, { ...fixture.checkout, CNAME: `${site.host}\n` });
  write(source, {
    ...component,
    "index.html": `<!doctype html><html><head><script type="module" src="${entry}"></script></head><body></body></html>`,
    "semio-site.json": JSON.stringify({ version: 1, release: id, entries: ["/" + path("app.js")], files: [] }),
    [path("semio-boot.js")]: 'import("./app.js");',
    [path("app.js")]: "export {};",
    [path(kept)]: "<svg/>",
    [path(omitted)]: "{}",
  });
  const receipt = await publishStaticSite({ source, target, site, image });
  expect(receipt.files.map(file => file.path)).toContain(path(kept));
  expect(receipt.files.map(file => file.path)).not.toContain(path(omitted));
  const document = elements(parse(readFileSync(join(target, "index.html"), "utf8")) as unknown as Node);
  expect(document.filter(node => node.nodeName === "script").map(node => get(node, "src"))).toContain(entry);
});


test("admission preserves the deployed release across repeated staging before a push", async () => {
  const { deployed, active, staged, next, published, stable } = releaseAdmission;
  const site = { ...fixture.site, versioned: { stableRoots: ["cad-assets"] } };
  const target = join(work, "release-admission"), preview = join(work, "release-preview"), boot = (id: string) => `r/${id}/semio-boot.js`;
  const page = (id: string) => `<!doctype html><html><head><script type="module" src="/${boot(id)}"></script></head><body></body></html>`;
  const paths = { "index.html": page(active), [boot(deployed)]: "export const deployed = 1;", [boot(active)]: "export const active = 1;", [stable]: "{}" };
  write(target, { ...fixture.checkout, ...paths, CNAME: site.host + "\n" });
  write(preview, { ...fixture.checkout, CNAME: site.host + "\n" });
  const baseline = {
    version: 1 as const, host: site.host, release: active,
    files: Object.keys(paths).map(path => {
      const bytes = readFileSync(join(target, path));
      return { path, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
    }),
  };
  const validate = new Ajv({ strict: false }).compile({ ...schema, $ref: "#/definitions/Receipt" });
  expect(validate(baseline)).toBe(true);
  const promote = async (id: string, evidence: { baseline?: typeof baseline; deployedRelease?: string } = {}) => {
    const source = join(work, "release-admission-" + id);
    const app = `r/${id}/app.js`;
    write(source, {
      "index.html": page(id),
      "semio-site.json": JSON.stringify({ version: 1, release: id, entries: ["/" + app], files: [] }),
      [boot(id)]: 'import("./app.js");',
      [app]: "export {};",
      [stable]: "{}",
    });
    const verifiedPreview = await publishStaticSite({ source, target: preview, site, image, dryRun: true });
    return publishStaticSite({ source, target, site, image, verifiedPreview: { scope: "distribution", receipt: verifiedPreview }, ...evidence });
  };
  const changed = { ...baseline, files: baseline.files.map(file => file.path === boot(deployed) ? { ...file, sha256: "0".repeat(64) } : file) };
  await expect(promote(staged, { baseline: changed, deployedRelease: deployed })).rejects.toThrow("A previously published file changed");
  expect(readFileSync(join(target, "index.html"), "utf8")).toBe(page(active));
  expect(existsSync(join(target, rules.receipt))).toBe(false);
  const admitted = await promote(staged, { baseline, deployedRelease: deployed });
  expect(validate(admitted)).toBe(true);
  expect(admitted.deployedRelease).toBe(deployed);
  for (const id of [deployed, active, staged]) expect(existsSync(join(target, boot(id)))).toBe(true);
  const pinned = await promote(next);
  expect(pinned.deployedRelease).toBe(deployed);
  for (const id of [deployed, staged, next]) expect(existsSync(join(target, boot(id)))).toBe(true);
  expect(existsSync(join(target, boot(active)))).toBe(false);
  const afterPush = await promote(published, { deployedRelease: next });
  expect(afterPush.deployedRelease).toBe(next);
  expect(existsSync(join(target, boot(deployed)))).toBe(false);
  expect(readFileSync(join(target, stable), "utf8")).toBe("{}");
  const document = elements(parse(readFileSync(join(target, "index.html"), "utf8")) as unknown as Node);
  expect(document.filter(node => node.nodeName === "script").map(node => get(node, "src"))).toContain("/" + boot(published));
});

test("sites and rules match the schema, judged by an independent validator", () => {
  const ajv = new Ajv({ strict: true }).addSchema(schema);
  const validate = (definition: string, value: unknown) => ajv.validate(`${schema.$id}#/definitions/${definition}`, value);
  expect(validate("Sites", sites), ajv.errorsText()).toBe(true);
  expect(validate("Rules", rules), ajv.errorsText()).toBe(true);
  expect(validate("Site", fixture.site), ajv.errorsText()).toBe(true);
});

test("the Raster Pages host serves the bilingual Raster editor and its engines", async () => {
  const site = (sites as Readonly<Record<string, import("../🟦️.ts").StaticSite>>)[rasterPages.id];
  expect(site?.panes).toEqual(rasterPages.panes);
  expect(site?.engines).toEqual(rasterPages.engines);
  expect(Object.keys(site!.title)).toEqual(rasterPages.languages);
  expect(Object.values(site!.title)).toEqual(rasterPages.titles);
  const source = join(work, "raster-build"), target = join(work, "raster-checkout");
  write(target, { ...fixture.checkout, CNAME: rasterPages.host + "\n" });
  write(source, { "index.html": fixture.index, ...Object.fromEntries(Object.keys(rasterPages.publicationFiles).map(path => [path, "{}"])) });
  const published = await publishStaticSite({ source, target, site: site!, image });
  for (const [path, included] of Object.entries(rasterPages.publicationFiles)) {
    expect(published.files.some(file => file.path === path), path).toBe(included);
    expect(existsSync(join(target, path)), path).toBe(included);
  }
  expect(sourceOffer.licence).toBe(rasterPages.source.licence);
  expect(new URL(sourceOffer.url).href).toBe(rasterPages.source.url);
  expect(sourceOffer.label).toEqual(rasterPages.source.labels);
  const document = elements(parse(staticSiteHtml(fixture.index, site!)) as unknown as Node);
  expect(get(document.find(node => get(node, "rel") === "canonical")!, "href")).toBe(`https://${rasterPages.host}/`);
});

test("the head carries the bilingual metadata an HTML parser reads back", () => {
  const all = elements(parse(staticSiteHtml(fixture.index, fixture.site)) as unknown as Node);
  expect(get(all.find(node => node.nodeName === "html")!, "lang")).toBe("en");
  const titles = all.filter(node => node.nodeName === "title");
  expect(titles.map(node => node.childNodes![0]!.value)).toEqual([fixture.head.title]);
  expect(all.filter(node => get(node, "name") === "description").map(node => get(node, "content"))).toEqual([fixture.head.description]);
  expect(get(all.find(node => get(node, "rel") === "canonical")!, "href")).toBe(fixture.head.canonical);
  for (const [property, content] of Object.entries(fixture.head.properties)) expect(get(all.find(node => get(node, "property") === property)!, "content"), property).toBe(content);
  const recovery = elements(parse(staticSiteNotFoundHtml(staticSiteHtml(fixture.index, fixture.site))) as unknown as Node);
  expect(get(recovery.find(node => node.nodeName === "base")!, "href")).toBe("/");
  expect(new URL(get(recovery.find(node => get(node, "type") === "module")!, "src")!, `https://${fixture.site.host}/`).pathname).toBe("/assets/app-1a2b.js");
});

test("a site leaves out exactly the folders and file types it names, as an independent glob matcher sees it", () => {
  const oracle = picomatch(fixture.omit.patterns.map(pattern => pattern.startsWith("*") ? `**/${pattern}` : `${pattern}**`));
  for (const [path, omitted] of Object.entries(fixture.omit.paths)) {
    expect(staticSiteOmits(fixture.omit.patterns, path), path).toBe(omitted);
    expect(oracle(path), path).toBe(omitted);
  }
});

test("forbidden content is found", () => {
  for (const row of fixture.findings) expect(staticSiteFindings(new TextEncoder().encode(row.text), [fixture.word]).map(finding => finding.split(":")[0]), row.text).toEqual(row.kind ? [row.kind] : []);
});

test("the publisher checks the bytes inside precompressed component cores", async () => {
  const fixtureCore = rasterPages.compressedCore;
  for (const row of fixtureCore.cases) {
    const source = join(work, "gzip-" + row.id, "source"), target = join(work, "gzip-" + row.id, "checkout");
    write(target, fixture.checkout);
    write(source, { "index.html": fixture.index, [fixtureCore.path]: row.text });
    if (!("plain" in row)) {
      const gzip = gzipSync(row.text);
      writeFileSync(join(source, fixtureCore.path), gzip);
      const decoded = new Response(gzip).body!.pipeThrough(new DecompressionStream("gzip"));
      expect(await new Response(decoded).text()).toBe(row.text);
    }
    const publish = publishStaticSite({ source, target, site: fixture.site, image });
    if ("error" in row) await expect(publish, row.id).rejects.toThrow(row.error);
    else await publish;
    expect(existsSync(join(target, fixtureCore.path)), row.id).toBe(row.publish);
  }
});

test("a publication replaces only what an earlier one wrote", async () => {
  const root = join(work, "replace"), target = join(root, "checkout");
  write(target, fixture.checkout);
  for (const [id, build] of [["first", fixture.first], ["second", fixture.second]] as const) {
    const source = join(root, id);
    write(source, { "index.html": fixture.index, ...(build as Files) });
    const receipt = await publishStaticSite({ source, target, site: fixture.site, image });
    expect(receipt.files.map(file => file.path)).toEqual(fixture.published[id]);
    expect(listing(target)).toEqual([...fixture.kept, ...fixture.published[id], rules.receipt].sort());
    for (const file of receipt.files) expect(createHash("sha256").update(readFileSync(join(target, file.path))).digest("hex")).toBe(file.sha256);
    for (const path of fixture.kept) expect(readFileSync(join(target, path), "utf8")).toBe((fixture.checkout as Record<string, string>)[path]!);
    expect(existsSync(`${target}.publishing`)).toBe(false);
  }
  expect(existsSync(join(target, "old"))).toBe(false);
});

test("publication preserves edits to owned files and can repair missing non-retained files", async () => {
  const root = join(work, "owned-checkout-edits"), target = join(root, "checkout"), first = join(root, "first"), second = join(root, "second");
  write(target, fixture.checkout);
  write(first, { "index.html": fixture.index, ...(fixture.first as Files) });
  write(second, { "index.html": fixture.index, ...(fixture.second as Files) });
  await publishStaticSite({ source: first, target, site: fixture.site, image });
  const snapshot = () => listing(target).map(path => [path, readFileSync(join(target, path))]);
  const { replace, retire } = fixture.ownedCheckoutChanges;
  for (const [path, sameLength] of [[replace, true], [retire, false]] as const) {
    const installed = join(target, path);
    const original = readFileSync(installed);
    writeFileSync(installed, Buffer.alloc(original.length + Number(!sameLength), "x"));
    const before = snapshot();
    await expect(publishStaticSite({ source: second, target, site: fixture.site, image, dryRun: true }), path).rejects.toThrow(`A previously published file changed: ${path}`);
    await expect(publishStaticSite({ source: second, target, site: fixture.site, image }), path).rejects.toThrow(`A previously published file changed: ${path}`);
    expect(snapshot(), path).toEqual(before);
    expect(existsSync(`${target}.publishing`), path).toBe(false);
    writeFileSync(installed, original);
  }
  rmSync(join(target, replace));
  rmSync(join(target, retire));
  const receipt = await publishStaticSite({ source: second, target, site: fixture.site, image });
  expect(receipt.files.map(file => file.path)).toEqual(fixture.published.second);
  expect(existsSync(join(target, replace))).toBe(true);
  expect(existsSync(join(target, retire))).toBe(false);
});

test("a refused publication leaves the checkout unchanged", async () => {
  for (const row of fixture.refusals as { id: string; checkout?: Files; source?: Files; remove?: string[]; maximumFileBytes?: number; maximumTotalBytes?: number; error: string }[]) {
    const root = join(work, row.id), target = join(root, "checkout"), source = join(root, "source");
    write(target, { ...fixture.checkout, ...row.checkout });
    for (const path of row.remove ?? []) rmSync(join(target, path), { recursive: true });
    write(source, { "index.html": fixture.index, ...(fixture.second as Files), ...row.source });
    const before = listing(target);
    await expect(publishStaticSite({ source, target, site: fixture.site, image, rules: { ...rules, maximumFileBytes: row.maximumFileBytes ?? rules.maximumFileBytes, maximumTotalBytes: row.maximumTotalBytes ?? rules.maximumTotalBytes } }), row.id).rejects.toThrow(row.error);
    expect(listing(target), row.id).toEqual(before);
    expect(existsSync(`${target}.publishing`), row.id).toBe(false);
  }
});

test("cancellation and a failing apply restore the previous publication", async () => {
  const root = join(work, "restore"), target = join(root, "checkout"), first = join(root, "first"), second = join(root, "second");
  write(target, fixture.checkout);
  write(first, { "index.html": fixture.index, ...(fixture.first as Files) });
  write(second, { "index.html": fixture.index, ...(fixture.second as Files) });
  await publishStaticSite({ source: first, target, site: fixture.site, image });
  const snapshot = () => listing(target).map(path => `${path}\n${readFileSync(join(target, path), "utf8")}`);
  const before = snapshot();
  const cancelled = new AbortController();
  await expect(publishStaticSite({ source: second, target, site: fixture.site, image, signal: cancelled.signal, progress: () => cancelled.abort(new Error("cancelled")) })).rejects.toThrow("cancelled");
  expect(snapshot()).toEqual(before);
  await expect(publishStaticSite({ source: second, target, site: fixture.site, image, progress: row => { if (row.phase === "apply" && row.done === 3) throw new Error("interrupted"); } })).rejects.toThrow("interrupted");
  expect(snapshot()).toEqual(before);
  expect(await recoverStaticSite(target)).toBe(false);
});

test("a packed release installs whole directories and restores them on interrupted promotion", async () => {
  const target = join(work, "packed-checkout");
  const { previous, next, add } = fixture.packedInstallation;
  const snapshot = () => Object.fromEntries(listing(target).map(path => [path, readFileSync(join(target, path), "utf8")]));
  const plan = { remove: add, add };
  write(target, { ...fixture.checkout, ...previous });
  write((await prepareStaticSiteInstallationV1(target)).staged, next);
  const controller = new AbortController();
  await expect(installPreparedStaticSiteV1(target, plan, {
    signal: controller.signal,
    progress: () => {
      expect(readFileSync(join(target, "index.html"), "utf8")).toBe(previous["index.html"]);
      controller.abort(new Error("stop after installing the assets"));
    },
  })).rejects.toThrow("stop after installing the assets");
  expect(snapshot()).toEqual({ ...fixture.checkout, ...previous });
  write((await prepareStaticSiteInstallationV1(target)).staged, next);
  await installPreparedStaticSiteV1(target, plan);
  expect(snapshot()).toEqual({ ...fixture.checkout, ...next });
  const index = elements(parse(readFileSync(join(target, "index.html"), "utf8")) as unknown as Node);
  const entry = index.find(node => node.nodeName === "script")!;
  expect(listing(target)).toContain(get(entry, "src")!.slice(1));
  expect(await recoverStaticSite(target)).toBe(false);
});

test("recovery finishes when an earlier rollback already restored the entry page", async () => {
  const target = join(work, "partly-recovered");
  const { previous, next, add } = fixture.packedInstallation;
  write(target, { ...fixture.checkout, ...next, "index.html": previous["index.html"] });
  const { work: transaction, staged } = await prepareStaticSiteInstallationV1(target);
  write(staged, { "index.html": next["index.html"] });
  write(join(transaction, "old"), { "r/old/entry.js": previous["r/old/entry.js"] });
  write(transaction, { "journal.json": JSON.stringify({ remove: add, add }) });
  expect(await recoverStaticSite(target)).toBe(true);
  expect(listing(target)).toEqual([...fixture.kept, ...Object.keys(previous)].sort());
  expect(readFileSync(join(target, "index.html"), "utf8")).toBe(previous["index.html"]);
});

test("a dry run lists what a publication writes, replaces and removes and changes nothing", async () => {
  const root = join(work, "plan"), target = join(root, "checkout"), first = join(root, "first"), second = join(root, "second");
  write(target, fixture.checkout);
  write(first, { "index.html": fixture.index, ...(fixture.first as Files) });
  write(second, { "index.html": fixture.index.replace("root", "main"), ...(fixture.second as Files) });
  await publishStaticSite({ source: first, target, site: fixture.site, image });
  const snapshot = () => listing(target).map(path => `${path}\n${readFileSync(join(target, path), "utf8")}`);
  const before = snapshot();
  let planned: unknown, preview: string | undefined;
  const receipt = await publishStaticSite({
    source: second, target, site: fixture.site, image, dryRun: true,
    changes: changes => { planned = changes; },
    inspectPreview: async (folder, evidence) => {
      preview = folder;
      for (const name of ["index.html", "404.html"]) {
        const bytes = readFileSync(join(folder, name));
        const row = evidence.files.find(file => file.path === name);
        expect(row).toEqual({ path: name, bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") });
        expect(parse(bytes.toString()).childNodes.some(node => node.nodeName === "html")).toBe(true);
      }
      expect(snapshot()).toEqual(before);
    },
  });
  expect(receipt.files.length).toBeGreaterThan(0);
  expect(preview).toBeDefined();
  expect(existsSync(preview!)).toBe(false);
  expect(planned).toEqual(fixture.plan);
  expect(snapshot()).toEqual(before);
  expect(existsSync(`${target}.publishing`)).toBe(false);
});

test("leaving out a part of a split file refuses the publication", async () => {
  const root = join(work, "omitted-part"), target = join(root, "checkout"), source = join(root, "source");
  write(target, fixture.checkout);
  write(source, { "index.html": fixture.index });
  const bytes = new TextEncoder().encode("module"), part = gzipSync(bytes);
  write(source, { "semio-site.json": JSON.stringify({ version: 1, entries: [], files: [{ path: "/core.wasm", load: "startup", type: "application/wasm", bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), parts: [{ path: "/semio-parts/a.gzpart", bytes: part.length }] }] }) });
  mkdirSync(join(source, "semio-parts"), { recursive: true });
  writeFileSync(join(source, "semio-parts/a.gzpart"), part);
  await expect(publishStaticSite({ source, target, site: { ...fixture.site, omit: ["*.gzpart"] }, image })).rejects.toThrow("leaves out a part");
});

test("the active publication must still serve all required groups after filtering", async () => {
  const root = join(work, "r"), target = join(root, "c"), source = join(root, "s"), packed = join(root, "p");
  const { receipt, core, compressed, stable } = requiredPublication;
  const site = { ...fixture.site, versioned: { stableRoots: ["assets"] }, requiredFiles: ["index.html", receipt, [compressed, core], stable] };
  write(target, fixture.checkout);
  write(source, {
    "index.html": '<html><head></head><body><script type="module" src="/app.js"></script></body></html>',
    "app.js": "export {};",
    [receipt]: "{}",
    [core]: { repeat: 96 },
    [stable]: "{}",
  });
  await verifyStaticSiteInputs(source, site.requiredFiles);
  const manifest = await packStaticSite({ source, out: packed, versioned: site.versioned, splitAboveBytes: 64 });
  expect(manifest.files.map(file => file.path)).toEqual([`/r/${manifest.release}/${core}`]);
  const before = listing(target);
  const stop = new AbortController();
  const cancelled = new Error("cancel packed verification");
  const verified: { done: number; total: number; path: string }[] = [];
  await expect(publishStaticSite({ source: packed, target, site, image, signal: stop.signal, progress: (row) => {
    if (row.phase !== "verify") return;
    verified.push({ done: row.done, total: row.total, path: row.path });
    stop.abort(cancelled);
  } })).rejects.toBe(cancelled);
  expect(verified).toEqual([{ done: 0, total: 1, path: manifest.files[0]!.path }]);
  expect(listing(target)).toEqual(before);
  expect(existsSync(`${target}.publishing`)).toBe(false);
  await expect(publishStaticSite({ source: packed, target, site: { ...site, omit: ["plugin/"] }, image, dryRun: true })).rejects.toThrow(receipt);
  expect(listing(target)).toEqual(before);
  const admitted = await publishStaticSite({ source: packed, target, site, image, dryRun: true });
  expect(admitted.files.some(file => file.path === stable)).toBe(true);
  expect(admitted.files.some(file => file.path === `r/${manifest.release}/${receipt}`)).toBe(true);
  for (const file of admitted.files) for (const root of [target, `${target}.publishing/new`, `${target}.publishing/old`]) expect(join(root, file.path).length).toBeLessThanOrEqual(rules.maximumPathUnits);
  await publishStaticSite({ source: packed, target, site, image });
});

test("serving declares a service for as long as it serves", async () => {
  const root = join(work, "serve"), stop = new AbortController(), before = scriptProcessServiceCountV1();
  write(root, { "index.html": "<p>served</p>" });
  let answered: Promise<string> | undefined, during = 0;
  await holdStaticSite(root, 0, stop.signal, origin => { during = scriptProcessServiceCountV1(); answered = fetch(origin).then(response => response.text()).finally(() => stop.abort()); });
  expect(await answered).toBe("<p>served</p>");
  expect([during, scriptProcessServiceCountV1()]).toEqual([before + 1, before]);
});


test("installation checks the final, staged and backup path budgets before writing", () => {
  const target = join(work, "a".repeat(240 - work.length - 1));
  const path = "app.js";
  expect(join(target, path).length).toBeLessThanOrEqual(rules.maximumPathUnits);
  expect(join(target + ".publishing", "new", path).length).toBeGreaterThan(rules.maximumPathUnits);
  expect(() => assertStaticSiteInstallationPathsV1(target, [path], rules.maximumPathUnits)).toThrow("Path exceeds 256 characters");
  expect(() => assertStaticSiteInstallationPathsV1(target, [path], 512)).toThrow("Path exceeds 256 characters");
  expect(() => assertStaticSiteInstallationPathsV1(join(work, "short"), [path], rules.maximumPathUnits)).not.toThrow();
});


test("publication refuses a journal path above the limit before staging", async () => {
  const target = join(work, "a".repeat(240 - work.length - 1)), source = join(work, "path-source");
  write(target, fixture.checkout);
  write(source, { "index.html": fixture.index, ...(fixture.first as Files) });
  const before = listing(target);
  await expect(publishStaticSite({ source, target, site: fixture.site, image, dryRun: true })).rejects.toThrow("Path exceeds 256 characters");
  await expect(publishStaticSite({ source, target, site: fixture.site, image })).rejects.toMatchObject({ code: "invalid", key: "process.leases.materialized-absolute-path-exceeds-256-characters" });
  expect(listing(target)).toEqual(before);
  expect(existsSync(target + ".publishing")).toBe(false);
});



test("site admission accepts authored startup roots and refuses malformed roots", () => {
  const value = { ...fixture.site, startupRoots: ["plugin/core"] };
  const validate = new Ajv({ strict: false }).compile({ ...schema, $ref: "#/definitions/Site" });
  expect(validate(value)).toBe(true);
  expect(admitStaticSiteV1(value)).toEqual(value);
  expect(() => admitStaticSiteV1({ ...value, startupRoots: ["../escape"] })).toThrow();
});

test("verified dry-run includes retained release files and cannot inspect a live publication", async () => {
  const root = join(work, "retained-preview"), target = join(root, "checkout"), one = join(root, "one"), two = join(root, "two");
  const site = { ...fixture.site, versioned: { stableRoots: ["assets"] } };
  const build = (folder: string, id: string) => write(folder, {
    "index.html": '<html><head></head><body></body></html>',
    "semio-site.json": JSON.stringify({ version: 1, release: id, entries: [`/r/${id}/app.js`], files: [] }),
    [`r/${id}/semio-boot.js`]: 'import("./app.js");',
    [`r/${id}/app.js`]: 'export {};',
    "assets/shared.json": '{}',
  });
  const first = "111111111111", second = "222222222222";
  write(target, fixture.checkout); build(one, first); build(two, second);
  await publishStaticSite({ source: one, target, site, image });
  let inspected = false;
  const preview = await publishStaticSite({ source: two, target, site, image, dryRun: true, inspectPreview: async (folder, receipt) => {
    for (const row of receipt.files) {
      const bytes = readFileSync(join(folder, row.path));
      expect({ bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") }).toEqual({ bytes: row.bytes, sha256: row.sha256 });
    }
    inspected = true;
  } });
  expect(inspected).toBe(true);
  const incomplete = { ...preview, files: preview.files.filter(file => file.path !== `r/${first}/app.js`) };
  expect(incomplete.files.length).toBe(preview.files.length - 1);
  await expect(publishStaticSite({ source: two, target, site, image, verifiedPreview: { scope: "publication", receipt: incomplete } })).rejects.toThrow("Verified package changed");
  await expect(publishStaticSite({ source: two, target, site, image, verifiedPreview: { scope: "publication", receipt: preview } })).resolves.toEqual(preview);
  await expect(publishStaticSite({ source: two, target, site, image, inspectPreview: async () => {} })).rejects.toThrow("dry run");
});
