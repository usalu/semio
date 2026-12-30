import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { publishStaticSite, staticSiteOmits, type StaticSite } from "../🟦️.ts";
import { packStaticSite } from "../📦️pack/🟦️.ts";
import { verifyStaticSiteInputs } from "../🎛️sites/🟦️.ts";
import sites from "../🎛️sites/🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import fixture from "./🧫️fixtures/gltf-pages.json" with { type: "json" };

test("glTF Pages declares its release inputs and bilingual metadata", () => {
  const site = (sites as Record<string, StaticSite>).gltf!;
  const validate = new Ajv({ strict: true }).addSchema(schema).getSchema(`${schema.$id}#/definitions/Site`)!;
  expect(validate(site), validate.errors?.toString()).toBe(true);
  expect(site.host).toBe(fixture.host);
  expect(site.panes).toEqual(fixture.panes);
  expect(Object.keys(site.title)).toEqual(fixture.languages);
  expect(Object.keys(site.description)).toEqual(fixture.languages);
  expect(site.requiredFiles).toEqual(fixture.required);
  expect(site.packages).toEqual(fixture.packages);
  expect(site.requiredApps).toEqual([{ descriptor: fixture.descriptor, app: fixture.app }]);
  for (const path of fixture.required.flat()) expect(staticSiteOmits(site.omit ?? [], path)).toBe(false);
});

test("glTF release admission rejects each missing or empty component artifact", async () => {
  const site = (sites as Record<string, StaticSite>).gltf!;
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "gltf-pages-"));
  const put = async (path: string, value = "fixture") => {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), value);
  };
  try {
    for (const path of fixture.required.map(row => typeof row === "string" ? row : row[0]!)) await put(path);
    await put(fixture.descriptor, JSON.stringify({ manifest: { apps: [{ id: fixture.app }] } }));
    await verifyStaticSiteInputs(root, site.requiredFiles, undefined, site.requiredApps);
    for (const path of fixture.required.map(row => typeof row === "string" ? row : row[0]!)) {
      await rm(join(root, path));
      await expect(verifyStaticSiteInputs(root, site.requiredFiles, undefined, site.requiredApps)).rejects.toThrow(path);
      await put(path, "");
      await expect(verifyStaticSiteInputs(root, site.requiredFiles, undefined, site.requiredApps)).rejects.toThrow(path);
      await put(path, path === fixture.descriptor ? JSON.stringify({ manifest: { apps: [{ id: fixture.app }] } }) : "fixture");
    }
    const appOracle = new Ajv().compile({ type: "object", required: ["manifest"], properties: { manifest: { type: "object", required: ["apps"], properties: { apps: { type: "array", contains: { type: "object", required: ["id"], properties: { id: { const: fixture.app } } } } } } } });
    for (const descriptor of [{ manifest: { apps: [{ id: fixture.app }] } }, { manifest: { apps: [{ id: "other" }] } }, { manifest: { apps: [] } }, {}]) {
      await put(fixture.descriptor, JSON.stringify(descriptor));
      if (appOracle(descriptor)) await expect(verifyStaticSiteInputs(root, site.requiredFiles, undefined, site.requiredApps)).resolves.toBeUndefined();
      else await expect(verifyStaticSiteInputs(root, site.requiredFiles, undefined, site.requiredApps)).rejects.toThrow(fixture.app);
    }
    await put(fixture.descriptor, "{");
    await expect(verifyStaticSiteInputs(root, site.requiredFiles, undefined, site.requiredApps)).rejects.toThrow(fixture.app);
    await put(fixture.descriptor, JSON.stringify({ manifest: { apps: [{ id: fixture.app }] } }));
    for (const pair of fixture.required.filter((row): row is string[] => Array.isArray(row))) {
      await rm(join(root, pair[0]!));
      await put(pair[1]!);
      await verifyStaticSiteInputs(root, site.requiredFiles);
    }
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("the canonical mesh descriptor declares the glTF editor", async () => {
  const descriptor = JSON.parse(await readFile("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔺️mesh/🧩️component/🔣️.json", "utf8"));
  expect(descriptor.manifest.pluginId).toBe("stdio-mesh");
  expect(descriptor.manifest.apps.filter((app: { id: string }) => app.id === fixture.app)).toHaveLength(1);
});

test("the variant selects a valid static local site for the same editor", async () => {
  const root = "✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf";
  const contribution = JSON.parse(await readFile(join(root, "🧬️schema/🔣️.json"), "utf8"));
  const declaration = JSON.parse(await readFile(contribution.site, "utf8"));
  const siteSchema = JSON.parse(await readFile("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json", "utf8"));
  const validate = new Ajv({ strict: true }).addKeyword("x-semio-host-limits").compile(siteSchema);
  expect(validate(declaration), JSON.stringify(validate.errors)).toBe(true);
  expect(declaration.staticLocalStorage).toBe(true);
  const build = await readFile(contribution.viteConfig, "utf8");
  for (const option of fixture.buildOptions) expect(build).toContain(option);
  expect(declaration.engines).toEqual(["editor"]);
  expect(declaration.editors.map((editor: { variant: string }) => editor.variant)).toEqual(fixture.panes);
  expect(contribution.components.variants).toEqual(fixture.panes);
  const svg = await readFile(join(dirname(contribution.site), declaration.icon), "utf8");
  expect(svg).toContain("<svg");
  expect(declaration.editors[0].picture).toBe(declaration.icon);
});

test("glTF build packs and publishes its required components as a versioned release", async () => {
  const site = (sites as Record<string, StaticSite>).gltf!;
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "gltf-publish-"));
  const source = join(root, "source"), packed = join(root, "packed"), target = join(root, "checkout");
  const put = async (directory: string, path: string, value: string) => {
    await mkdir(dirname(join(directory, path)), { recursive: true });
    await writeFile(join(directory, path), value);
  };
  try {
    for (const path of fixture.required.map(row => typeof row === "string" ? row : row[0]!)) await put(source, path, path === "index.html" ? "<!doctype html><html><head></head><body><script type=\"module\" src=\"/app.js\"></script></body></html>" : "export {};");
    await put(source, fixture.descriptor, JSON.stringify({ manifest: { apps: [{ id: fixture.app }] } }));
    await put(source, "app.js", "export {};");
    await put(target, "README.md", "# checkout\n");
    await put(target, ".git/HEAD", "ref: refs/heads/main\n");
    await put(target, "CNAME", site.host + "\n");
    await verifyStaticSiteInputs(source, site.requiredFiles, undefined, site.requiredApps);
    const manifest = await packStaticSite({ source, out: packed, documentStorage: site.documentStorage, versioned: site.versioned, notices: { license: "LICENSE.md", modules: "node_modules", packages: site.packages! } });
    const image = new Uint8Array([137, 80, 78, 71]);
    const dryRun = await publishStaticSite({ source: packed, target, site, image, dryRun: true });
    const receipt = await publishStaticSite({ source: packed, target, site, image });
    expect(receipt).toEqual(dryRun);
    expect(receipt.release).toBe(manifest.release);
    const notice = await readFile(join(target, `r/${manifest.release}/NOTICE.txt`), "utf8").catch(() => readFile(join(target, "NOTICE.txt"), "utf8"));
    for (const name of fixture.packages) {
      const installed = JSON.parse(await readFile(join("node_modules", name, "package.json"), "utf8"));
      expect(notice).toContain(`## ${name} ${installed.version} (`);
    }
    for (const path of fixture.required.map(row => typeof row === "string" ? row : row[0]!).filter(path => path !== "index.html")) expect(receipt.files.map(file => file.path)).toContain(`r/${manifest.release}/${path}`);
    expect(await readFile(join(target, "CNAME"), "utf8")).toBe(site.host + "\n");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
