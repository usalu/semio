/** 🕸️ Renders this artifact's graph manifest files with the framework generator's own functions, without the capacity gate. */
import { join } from "node:path";
import { readGraphOutputCatalog } from "../../../../../../../../🧰️framework/🔨️modules/🕸️graph/🛂️manifest/📇️catalog/🟦️.ts";
import { renderGraphArtifacts } from "../../../../../../../../🧰️framework/🔨️modules/🕸️graph/🛂️manifest/📽️projection/🟦️.ts";
import { writeGraphArtifacts } from "../../../../../../../../🧰️framework/🔨️modules/🕸️graph/🛂️manifest/📤️publication/🟦️.ts";

const repo = process.cwd();
const artifact = join(repo, "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting");
const out = join(artifact, "🤖️generated");
const rendered = renderGraphArtifacts(repo, out, readGraphOutputCatalog(join(artifact, "🛂️manifest/📇️outputs.json")), false);
writeGraphArtifacts(out, rendered.artifacts);
console.log(`wrote ${rendered.manifestCount} manifests`);
