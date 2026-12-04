import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import corpus from "../🧫️fixtures/🎮️playground-registration/🔣️.json";

const root = resolve(import.meta.dirname, "../../../../../../..");
const library = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");

/** 🎮️ The cad variant is declared once on the hub component and reaches the playground catalog and the `dev playground` request unchanged. */
test("cad playground variant is registered like the independent TOML reading says", async () => {
  const declared = (Bun.TOML.parse(readFileSync(join(root, corpus.manifest), "utf8")) as { package: { metadata: { semio: { playground: { variant: string; app: string; devContribution: string; ports: Record<string, number> }[] } } } }).package.metadata.semio.playground.find(row => row.variant === corpus.variant);
  expect(declared).toMatchObject({ app: corpus.app, ports: corpus.ports, devContribution: corpus.devContribution });
  expect(existsSync(join(root, corpus.devContribution))).toBe(true);
  const { catalogBuildContributionV1 } = await import(pathToFileURL(join(root, "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts")).href);
  const { cacheInternals } = await import(pathToFileURL(join(library, "🏗️build/🕸️graph/📥️inference/🟨️.mjs")).href);
  const contribution = catalogBuildContributionV1({ readText: (path: string) => readFileSync(join(root, path), "utf8") });
  const rows = cacheInternals.collectPlaygroundCatalog([corpus.manifest], root, [contribution]) as { variant: string; pluginId: string; app: string; ports: Record<string, number>; cratePath: string }[];
  const row = rows.find(candidate => candidate.variant === corpus.variant);
  expect(row).toMatchObject({ pluginId: corpus.pluginId, app: corpus.app, ports: corpus.ports, devContribution: corpus.devContribution });
  expect(rows.filter(candidate => candidate.variant === corpus.variant)).toHaveLength(1);
  const targets = cacheInternals.pluginSiteTargetsForCrate(row!.cratePath, rows, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript", root);
  expect(targets[`build-${corpus.variant}-site`].dependsOn).toContain(`@semio-tech/framework-os-dev:build-${corpus.variant}-react`);
});

test("dev playground cad react prototype resolves to the cad request and refuses malformed variants", async () => {
  const { rootDevPlaygroundRequestV1 } = await import(pathToFileURL(join(library, "🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts")).href);
  expect(rootDevPlaygroundRequestV1(corpus.argv)).toEqual(corpus.request);
  for (const argv of corpus.rejectedArgv) expect(rootDevPlaygroundRequestV1(argv), argv.join(" ")).toBeNull();
});

test("every cad extension contributes the topic the cad hub consumes", () => {
  const semio = (manifest: string) => (Bun.TOML.parse(readFileSync(join(root, manifest), "utf8")) as { package: { metadata: { semio: { consumes?: string[]; contributes?: string[] } } } }).package.metadata.semio;
  expect(semio(corpus.manifest).consumes).toContain(corpus.topic);
  for (const manifest of corpus.contributors) expect(semio(manifest).contributes, manifest).toContain(corpus.topic);
});
