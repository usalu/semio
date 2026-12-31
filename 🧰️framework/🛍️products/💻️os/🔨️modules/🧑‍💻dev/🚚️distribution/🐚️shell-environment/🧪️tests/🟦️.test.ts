import { expect, test } from "bun:test";
import { Glob } from "bun";
import { fileURLToPath } from "node:url";
import schema from "../../../🌐️site/🧬️schema/🔣️.json";
import inputs from "../../⚙️inputs/🔣️.json";
import { siteStorageDefinesV1 } from "../🟦️.ts";
import { SITE_DECLARATION_ROUTES_V1, SITE_STATIC_LOCAL_STORAGE_V1, siteShellEnvironmentV1 } from "../🟦️.ts";

test("every field a site declaration may carry has a route into the build", () => {
  expect(Object.keys(SITE_DECLARATION_ROUTES_V1.site).sort()).toEqual(Object.keys(schema.properties).sort());
  expect(Object.keys(SITE_DECLARATION_ROUTES_V1.editor).sort()).toEqual(Object.keys(schema.properties.editors.items.properties).sort());
});

test("a declaration with browser storage builds the shell with the browser library, without the builder doing anything", () => {
  const environment = siteShellEnvironmentV1({ staticLocalStorage: true, engines: ["editor"], editors: [] }, {});
  expect(environment.SEMIO_SITE_ENGINES).toBe("editor");
  expect(siteStorageDefinesV1("build", undefined, { ...environment, SEMIO_STATIC_SITE: "1" })).toEqual({ "import.meta.env.VITE_S_DATA_DIR": '"/@browser"', "import.meta.env.VITE_S_BROWSER_STORE": '"1"' });
  expect(JSON.stringify(inputs)).toContain(SITE_STATIC_LOCAL_STORAGE_V1);
});

test("the actual Block Pages declaration selects the browser data folder", async () => {
  const file = new URL("../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🧱️block/🌐️site/🔣️.json", import.meta.url);
  const declaration = await Bun.file(file).json();
  const environment = siteShellEnvironmentV1(declaration, {});
  expect(siteStorageDefinesV1("build", undefined, { ...environment, SEMIO_STATIC_SITE: "1" })).toEqual({
    "import.meta.env.VITE_S_DATA_DIR": '"/@browser"',
    "import.meta.env.VITE_S_BROWSER_STORE": '"1"',
  });
});

test("the actual GIS Map and Terrain Pages declarations select browser storage", async () => {
  for (const [file, variant] of [["🗺️map.json", "gis2d"], ["🏔️terrain.json", "gis3d"]] as const) {
    const path = new URL(`../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🌐️site/${file}`, import.meta.url);
    const declaration = await Bun.file(path).json();
    expect(declaration.editors.map((editor: { variant: string }) => editor.variant)).toEqual([variant]);
    const environment = siteShellEnvironmentV1(declaration, {});
    expect(siteStorageDefinesV1("build", undefined, { ...environment, SEMIO_STATIC_SITE: "1" })).toEqual({
      "import.meta.env.VITE_S_DATA_DIR": JSON.stringify("/@browser"),
      "import.meta.env.VITE_S_BROWSER_STORE": JSON.stringify("1"),
    });
    expect(siteStorageDefinesV1("serve", undefined, environment)).not.toHaveProperty("import.meta.env.VITE_S_BROWSER_STORE");
  }
});

test("a field nobody routed stops the build", () => {
  expect(() => siteShellEnvironmentV1({ offline: true }, {})).toThrow("offline");
});

test("every site that can keep documents in the browser library declares it, so that none is built without a way to save", async () => {
  const root = fileURLToPath(new URL("../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/", import.meta.url));
  const undeclared: string[] = [];
  for await (const file of new Glob("*/🌐️site/*.json").scan({ cwd: root })) {
    const site = await Bun.file(root + file).json() as { readonly editors?: unknown; readonly staticLocalStorage?: boolean; readonly releaseAssets?: boolean };
    if (site.editors && !site.releaseAssets && site.staticLocalStorage !== true) undeclared.push(file);
  }
  expect(undeclared).toEqual([]);
});
