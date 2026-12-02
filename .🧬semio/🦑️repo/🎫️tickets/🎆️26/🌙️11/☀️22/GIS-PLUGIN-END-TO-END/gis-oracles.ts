import { mkdirSync } from "node:fs";
import { join, resolve } from "node:path";

const root = process.cwd();
const artifacts = resolve(root, "✏️s/🔌️plugins/🌍️gis/🗿️artifacts");
const map = join(artifacts, "🗺️gismap");
const terrain = join(artifacts, "🏔️gisterrain");
const scratch = join(import.meta.dirname, "🗑️generated");
mkdirSync(scratch, { recursive: true });
Object.assign(process.env, { TMPDIR: scratch, TMP: scratch, TEMP: scratch });

const { proveGisMapTilesV1 } = await import(join(map, "🗺️tiles/🧪️tests/🟦️.ts"));
console.log(`GIS map tiles ${await proveGisMapTilesV1(map)} cases passed`);

const { proveGisMapInferenceClientV1 } = await import(join(map, "💡️inference/🔌️client/🧪️tests/🟦️.ts"));
console.log(`GIS map inference client ${proveGisMapInferenceClientV1()} cases passed`);

const { proveGisControlledProposal } = await import(resolve(root, "🌎️hub/🧩️compositions/🌍️gis/🧪️tests/💡️inference-control/🟦️.ts"));
await proveGisControlledProposal(root);

const gisStandard = "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
await import(join(map, gisStandard, "🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🧪️tests/🔬️window/🟦️.ts"));
console.log("GIS map window ownership passed");
const { testGisTerrainWindowConfigContract } = await import(join(terrain, gisStandard, "🎭️modes/👁️view/🪟️windows/🏔️terrain/🎚️config/🧪️tests/🔬️contract/🟦️.ts"));
testGisTerrainWindowConfigContract();

const services = resolve(root, "✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests");
const { nativeServiceCompositionLaws } = await import(join(services, "🔌️service-composition/🟦️.ts"));
nativeServiceCompositionLaws(root);
const { serviceMcpCompositionOwnership } = await import(join(services, "🌉️mcp-composition/🟦️.ts"));
await serviceMcpCompositionOwnership(root);
