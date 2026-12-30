import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./raster-static-contribution.json" with { type: "json" };
import schema from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with { type: "json" };
import sites from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import { loadDevContribution, resolveDevContributionFile } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { distributionStaticSiteV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts";
import { siteEngineEnvironmentV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
import { validateJsonSchemaSubset } from "../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("the Raster contribution selects the static local release for its declared engines", async () => {
  const workspace = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
  const owner = join(workspace, "✏️s", "🧑‍💻dev", "🎭️variants", "🖨️raster");
  const devContribution = relative(workspace, join(owner, "🧬️schema", "🔣️.json")).replaceAll("\\", "/");
  const contribution = loadDevContribution(workspace, { devContribution });
  expect(contribution?.site).toBeString();
  const declaration = resolveDevContributionFile(workspace, contribution!.site!, contribution!.ownerRoot);
  const site = JSON.parse(await readFile(declaration, "utf8"));
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(site)).toBe(true);
  expect(validateJsonSchemaSubset(schema, site)).toEqual([]);
  expect(distributionStaticSiteV1(site)).toBe(fixture.staticBuild);
  expect(siteEngineEnvironmentV1(site, {}).SEMIO_SITE_ENGINES?.split(",")).toEqual(fixture.engines);
  expect(site.staticLocalStorage).toBe(fixture.staticLocalStorage);
  expect(Object.keys(site.title)).toEqual(fixture.languages);
  expect(site.editors.map(({ variant }: { variant: string }) => variant)).toEqual([fixture.variant]);
  expect(sites.raster.host).toBe(fixture.host);
  expect(sites.raster.engines).toEqual(fixture.hostEngines);
  const pictures = new Set<string>([site.icon, ...site.editors.map(({ picture }: { picture: string }) => picture)]);
  for (const picture of pictures) {
    const { width, height, format } = await sharp(join(dirname(declaration), picture)).metadata();
    expect(format).toBe("svg");
    expect(width).toBeGreaterThan(0);
    expect(height).toBeGreaterThan(0);
  }
});
