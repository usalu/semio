import { mkdirSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
const root = process.cwd();
const scratch = join(import.meta.dirname, "🗑️generated", "stdio-trust");
mkdirSync(scratch, { recursive: true });
Object.assign(process.env, { SEMIO_TEST_ARTIFACT_DIR: scratch, TMPDIR: scratch, TMP: scratch, TEMP: scratch });
const base = resolve(root, "🌎️hub/🧪️tests");
const pub = await import(join(base, "📮️trusted-publication-fixtures/🟦️.ts"));
for (const name of ["proveTrustedBootstrapCodecCaptureFixture", "proveTrustedGenerationStageFixture", "proveTrustedPublicationFixture"]) { await pub[name](root); console.log(name + " passed"); }
const boot = await import(join(base, "🏛️trusted-catalog-fixtures/🚀️stdio-gis-bootstrap-and-compiled-dependencies-fixtures/🟦️.ts"));
await boot.proveTrustedCompiledDependenciesFixture(root); console.log("proveTrustedCompiledDependenciesFixture passed");
const gis = await import(join(base, "🏛️trusted-catalog-fixtures/🗺️gis-retained-collaboration-and-publication-fixtures/🟦️.ts"));
await gis.proveTrustedGisRetainedBrowserFixture(root); await gis.proveTrustedGisMapCollaborationContractFixture(root);
const fixture = JSON.parse(readFileSync(join(root, "🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧪️tests/🧫️fixtures/🧬️stdio-gis-bootstrap/🔣️.json"), "utf8"));
await gis.proveTrustedGisPublicationFixture(root, fixture.publication); console.log("GIS retained and publication fixtures passed");
