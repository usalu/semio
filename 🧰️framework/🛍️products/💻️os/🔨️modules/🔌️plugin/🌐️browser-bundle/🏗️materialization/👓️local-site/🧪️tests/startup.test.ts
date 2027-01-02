import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { gunzipSync } from "node:zlib";
import Ajv from "ajv";
import { projectLocalSiteStartupV1, verifyLocalSiteStartupV1, verifyPublishedLocalSiteStartupV1 } from "../🚀️startup/🟦️.ts";
import { copyBrowserArtifacts } from "../../../📦️distribution/🟦️.ts";
import { prepareReleaseV1, releaseSiteV1 } from "../../../../../🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts";
import fixture from "./startup.json" with { type: "json" };

const row = (text: string) => ({ bytes: Buffer.byteLength(text), sha256: createHash("sha256").update(text).digest("hex") });

test("startup projects only held component and support files and verifies their Vite bytes", async () => {
  const files = { "🌉️bridge.js": fixture.bridge, "component.js": fixture.binding, "component.core.wasm": "core", "🧾️sources.json": "source" };
  const source = { root: "/held/component", owner: "component", destination: "plugins/component", shimDirectory: "plugins/vendor" };
  const member = { path: source.root, owner: source.owner, files: Object.keys(files), fileBytes: Object.fromEntries(Object.entries(files).map(([name, text]) => [name, row(text).bytes])), fileDigests: Object.fromEntries(Object.entries(files).map(([name, text]) => [name, row(text).sha256])) };
  const projected = await projectLocalSiteStartupV1([source], [member], async (_root, name) => Buffer.from(files[name as keyof typeof files]));
  expect(new Ajv().validate({ type: "array", items: { type: "object", required: ["path", "bytes", "sha256"], properties: { path: { type: "string", enum: fixture.paths }, bytes: { type: "integer", minimum: 0 }, sha256: { type: "string", pattern: "^[a-f0-9]{64}$" } }, additionalProperties: false }, minItems: 2, maxItems: 2 }, projected)).toBe(true);
  expect(projected).toEqual([{ path: fixture.paths[0], ...row(fixture.publishedBinding) }, { path: fixture.paths[1], ...row(fixture.bridge) }]);
  const vite = { files: projected.map(row => row.path), fileBytes: Object.fromEntries(projected.map(row => [row.path, row.bytes])), fileDigests: Object.fromEntries(projected.map(row => [row.path, row.sha256])) };
  expect(verifyLocalSiteStartupV1(projected, vite)).toEqual(projected.map(row => row.path));
  expect(() => verifyLocalSiteStartupV1(projected, { ...vite, fileDigests: {} })).toThrow();
  const core = { path: "plugins/component/component.core.wasm.gz.bin", ...row("core") };
  const published = [...projected.map(file => ({ ...file, start: true as const })), { path: core.path, ...row("gzip"), content: row("core"), start: true as const }];
  verifyPublishedLocalSiteStartupV1(projected, [core], published);
  expect(() => verifyPublishedLocalSiteStartupV1(projected, [core], published.map(file => file.path === core.path ? { ...file, start: undefined } : file))).toThrow();
  const raw = { ...core, path: "plugins/component/component.core.wasm" }, renamed = raw.path.replace(/\.wasm$/u, "-" + raw.sha256.slice(0, 16) + ".wasm.gz.bin");
  verifyPublishedLocalSiteStartupV1(projected, [raw], [...projected.map(file => ({ ...file, start: true as const })), { path: renamed, ...row("gzip"), content: row("core"), start: true as const }]);
  await expect(projectLocalSiteStartupV1([source], [{ ...member, owner: "other" }], async () => Buffer.from(""))).rejects.toThrow();
});

test("held component startup survives real copy and release preparation", async () => {
  const generated = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "startup-")), sourceRoot = join(root, "component"), viteRoot = join(root, "vite"), output = join(root, "release");
  const files = { "🌉️bridge.js": "export {};", "component.js": "export function instantiate(getCoreModule, imports, instantiateCore, options){return getCoreModule('component.core.wasm')}", "component.core.wasm": "12345678" };
  const source = { root: sourceRoot, owner: "component", destination: "plugins/component", shimDirectory: "plugins/vendor" };
  const member = { path: sourceRoot, owner: source.owner, files: Object.keys(files), fileBytes: Object.fromEntries(Object.entries(files).map(([name, text]) => [name, row(text).bytes])), fileDigests: Object.fromEntries(Object.entries(files).map(([name, text]) => [name, row(text).sha256])) };
  try {
    await mkdir(sourceRoot, { recursive: true });
    for (const [name, text] of Object.entries(files)) await writeFile(join(sourceRoot, name), text);
    await writeFile(join(sourceRoot, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: source.owner, files: member.files }));
    await mkdir(join(viteRoot, "assets"), { recursive: true });
    await writeFile(join(viteRoot, "index.html"), '<html><head></head><body><script type="module" src="/assets/entry.js"></script></body></html>');
    await writeFile(join(viteRoot, "assets/entry.js"), "export {};");
    await writeFile(join(viteRoot, "assets/lazy.js"), "export {};");
    await copyBrowserArtifacts(viteRoot, [source], { gzipComponentCores: true });
    const startup = await projectLocalSiteStartupV1([source], [member], (root, name) => readFile(join(root, name)));
    const corePath = source.destination + "/component.core.wasm.gz.bin", compressed = await readFile(join(viteRoot, corePath));
    expect(gunzipSync(compressed).toString()).toBe(files["component.core.wasm"]);
    const names = [...startup.map(file => file.path), corePath];
    const bytes = Object.fromEntries(await Promise.all(names.map(async path => [path, (await readFile(join(viteRoot, path))).length])));
    const digests = Object.fromEntries(await Promise.all(names.map(async path => [path, createHash("sha256").update(await readFile(join(viteRoot, path))).digest("hex")])));
    verifyLocalSiteStartupV1(startup, { files: names, fileBytes: bytes, fileDigests: digests });
    const core = { path: corePath, ...row(files["component.core.wasm"]) };
    const prepared = await prepareReleaseV1({ source: viteRoot, output, site: releaseSiteV1("stdio-ifc-4x3"), kind: "release", coreContent: [core], start: [...names, "assets/entry.js"] });
    verifyPublishedLocalSiteStartupV1(startup, [core], prepared.release.files);
    expect(prepared.release.files.find(file => file.path === "assets/lazy.js")?.start).toBeUndefined();
    const rawRoot = join(root, "raw"), rawOutput = join(root, "raw-release"), binding = "plugins/component/component.js", rawCore = "plugins/component/component.core.wasm";
    await mkdir(join(rawRoot, "plugins/component"), { recursive: true });
    await mkdir(join(rawRoot, "assets"), { recursive: true });
    await writeFile(join(rawRoot, "index.html"), '<html><head></head><body><script type="module" src="/assets/entry.js"></script></body></html>');
    await writeFile(join(rawRoot, "assets/entry.js"), "export {};");
    await writeFile(join(rawRoot, binding), files["component.js"]);
    await writeFile(join(rawRoot, rawCore), files["component.core.wasm"]);
    const rawRows = [{ path: binding, ...row(files["component.js"]) }], raw = { path: rawCore, ...row(files["component.core.wasm"]) };
    const rawRelease = await prepareReleaseV1({ source: rawRoot, output: rawOutput, site: releaseSiteV1("stdio-ifc-4x3"), kind: "release", coreContent: [raw], start: [binding, rawCore] });
    verifyPublishedLocalSiteStartupV1(rawRows, [raw], rawRelease.release.files);
    const renamed = "component.core-" + raw.sha256.slice(0, 16) + ".wasm.gz.bin";
    expect(await readFile(join(rawOutput, binding), "utf8")).toContain(renamed);
  } finally { await rm(root, { recursive: true, force: true }); }
});
