import { afterAll, expect, test } from "bun:test";
import Ajv from "ajv";
import { parse } from "parse5";
import picomatch from "picomatch";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { gzipSync } from "node:zlib";
import { dirname, join, relative } from "node:path";
import { publishStaticSite, recoverStaticSite, staticSiteFindings, staticSiteHtml, staticSiteNotFoundHtml, staticSiteOmits } from "../🟦️.ts";
import { holdStaticSite } from "../🗄️host/🟦️.ts";
import { scriptProcessServiceCountV1 } from "../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import rules from "../📏️rules/🔣️.json" with { type: "json" };
import sites from "../🎛️sites/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const work = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "static-site-"));
afterAll(() => rmSync(work, { recursive: true, force: true }));
type Files = Record<string, string | { repeat: number }>;
const write = (root: string, files: Files) => { mkdirSync(root, { recursive: true }); for (const [path, content] of Object.entries(files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), typeof content === "string" ? content : "x".repeat(content.repeat)); } };
const listing = (root: string, at = root): string[] => readdirSync(at, { withFileTypes: true }).flatMap(entry => entry.isDirectory() ? listing(root, join(at, entry.name)) : [relative(root, join(at, entry.name)).replaceAll("\\", "/")]).sort();
const image = new Uint8Array([137, 80, 78, 71]);
type Node = { nodeName: string; attrs?: { name: string; value: string }[]; childNodes?: Node[]; value?: string };
const elements = (node: Node): Node[] => [node, ...(node.childNodes ?? []).flatMap(elements)];
const get = (node: Node, name: string) => node.attrs?.find(row => row.name === name)?.value;

test("sites and rules match the schema, judged by an independent validator", () => {
  const ajv = new Ajv({ strict: true }).addSchema(schema);
  const validate = (definition: string, value: unknown) => ajv.validate(`${schema.$id}#/definitions/${definition}`, value);
  expect(validate("Sites", sites), ajv.errorsText()).toBe(true);
  expect(validate("Rules", rules), ajv.errorsText()).toBe(true);
  expect(validate("Site", fixture.site), ajv.errorsText()).toBe(true);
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

test("a dry run lists what a publication writes, replaces and removes and changes nothing", async () => {
  const root = join(work, "plan"), target = join(root, "checkout"), first = join(root, "first"), second = join(root, "second");
  write(target, fixture.checkout);
  write(first, { "index.html": fixture.index, ...(fixture.first as Files) });
  write(second, { "index.html": fixture.index.replace("root", "main"), ...(fixture.second as Files) });
  await publishStaticSite({ source: first, target, site: fixture.site, image });
  const snapshot = () => listing(target).map(path => `${path}\n${readFileSync(join(target, path), "utf8")}`);
  const before = snapshot();
  let planned: unknown;
  await publishStaticSite({ source: second, target, site: fixture.site, image, dryRun: true, changes: changes => { planned = changes; } });
  expect(planned).toEqual(fixture.plan);
  expect(snapshot()).toEqual(before);
  expect(existsSync(`${target}.publishing`)).toBe(false);
});

test("leaving out a part of a split file refuses the publication", async () => {
  const root = join(work, "omitted-part"), target = join(root, "checkout"), source = join(root, "source");
  write(target, fixture.checkout);
  write(source, { "index.html": fixture.index });
  const bytes = new TextEncoder().encode("module"), part = gzipSync(bytes);
  write(source, { "semio-site.json": JSON.stringify({ version: 1, entries: [], files: [{ path: "/core.wasm", type: "application/wasm", bytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex"), parts: [{ path: "/semio-parts/a.gzpart", bytes: part.length }] }] }) });
  mkdirSync(join(source, "semio-parts"), { recursive: true });
  writeFileSync(join(source, "semio-parts/a.gzpart"), part);
  await expect(publishStaticSite({ source, target, site: { ...fixture.site, omit: ["*.gzpart"] }, image })).rejects.toThrow("leaves out a part");
});

test("serving declares a service for as long as it serves", async () => {
  const root = join(work, "serve"), stop = new AbortController(), before = scriptProcessServiceCountV1();
  write(root, { "index.html": "<p>served</p>" });
  let answered: Promise<string> | undefined, during = 0;
  await holdStaticSite(root, 0, stop.signal, origin => { during = scriptProcessServiceCountV1(); answered = fetch(origin).then(response => response.text()).finally(() => stop.abort()); });
  expect(await answered).toBe("<p>served</p>");
  expect([during, scriptProcessServiceCountV1()]).toEqual([before + 1, before]);
});
