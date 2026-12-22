import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parse } from "smol-toml";
import { expect, test } from "vitest";
import { resolvePlaygroundBoot } from "@semio-tech/framework";
import { readGeneratedCatalogProjection } from "@semio-tech/plugin-registry/catalog-view";
import { buildPlaygroundSession } from "@semio-tech/plugin-registry/playground/session";
import { parsePlaygroundBlock } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🔎️discovery/🟦️.ts";
import { parseDevContribution } from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";
import { composeSpecificOsCatalogV1 } from "../../../../🧑‍💻dev/🧩️catalog/🟦️.ts";
import fixture from "./🔣️.json";

const here = dirname(fileURLToPath(import.meta.url));

test("the remodel editor launches with its authored browser contribution", () => {
  const root = resolve(here, "../../../../..");
  const read = (path: string) => readFileSync(resolve(root, path), "utf8");
  const source = read(fixture.manifest);
  const manifest = parse(source);
  const rows = (manifest.package as { metadata: { semio: { playground: { variant: string; devContribution?: string }[] } } }).metadata.semio.playground;
  const row = rows.find(candidate => candidate.variant === fixture.variant);
  expect(row).toMatchObject({ app: fixture.app, ports: fixture.ports, devContribution: fixture.ownerRoot + "/🧬️schema/🔣️.json" });
  const authored = source.split("[[package.metadata.semio.playground]]")[1]!.split("\n[")[0]!;
  const discovered = parsePlaygroundBlock(authored, "remodel", dirname(fixture.manifest));
  expect(discovered?.devContribution).toBe(row!.devContribution);
  const contribution = parseDevContribution(JSON.parse(read(discovered!.devContribution!)));
  expect(contribution.ownerRoot).toBe(fixture.ownerRoot);
  expect(read(contribution.browserEntry)).toContain("bootFrameworkOsDev");
  expect(read(contribution.viteConfig)).toContain("specificOsDevBuildInventoryV1");
});

test("the selected editor session names the remodel contribution", () => {
  const projection = readGeneratedCatalogProjection(resolve(here, "../../../../🧑‍💻dev/🧩️catalog/🤖️generated"));
  const session = buildPlaygroundSession(fixture.variant, projection);
  expect(projection.playgrounds.find(row => row.variant === fixture.variant)?.devContribution).toBe(fixture.ownerRoot + "/🧬️schema/🔣️.json");
  expect(session.defaultAppId).toBe(fixture.app);
  expect(session.plugins.map(plugin => plugin.pluginId)).toContain("remodel");
});

test("the browser boots the same remodel editor", () => {
  const { catalog } = composeSpecificOsCatalogV1("http://localhost:6063/", {
    maxBytes: 2097152,
    maxRows: 512,
    maxEdges: 4096,
    maxWork: 65536,
    deadlineMs: performance.now() + 30000,
    now: () => performance.now(),
    cancelled: () => false,
    progress: () => {},
  });
  const boot = resolvePlaygroundBoot(catalog, fixture.variant);
  expect(boot.dependencyErrors).toEqual([]);
  expect(boot.defaultAppId).toBe(fixture.app);
  expect(boot.plugins.map(plugin => plugin.pluginId).sort()).toContain("remodel");
});
