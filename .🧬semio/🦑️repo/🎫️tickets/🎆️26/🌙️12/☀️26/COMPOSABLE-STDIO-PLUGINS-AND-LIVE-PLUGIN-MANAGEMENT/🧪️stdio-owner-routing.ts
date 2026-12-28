import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import { claimOwnedArtifactKinds } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { artifactKindActivationOwner } from "../../../../../../../🧰️framework/🔨️modules/🎠️kernel/📚️plugin-catalog/🟦️.ts";

const workspace = new URL("../../../../../../../", import.meta.url);
const hub = new URL("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/", workspace);
const artifacts = new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/", workspace);
const rows: { pluginId: string; dependsOn: string[]; activationEvents: string[] }[] = [
  { pluginId: "stdio", dependsOn: [], activationEvents: ["on-artifact-kind:s.stdio.md"] },
];
const specs = [["stdio-image", "🖼️image", "jpg", "📸️jpg"], ["stdio-video", "🎬️video", "mp4", "🎥️mp4"], ["stdio-office", "💼️office", "csv", "📊️csv"]];
for (const [pluginId, owner, artifact, directory] of specs) {
  const source = readFileSync(new URL(owner + "/🦀️.rs", hub), "utf8");
  const schema = JSON.parse(readFileSync(new URL(directory + "/📜️artifact-definition.json", artifacts), "utf8"));
  assert(source.includes(`builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_${artifact}::definition()?.identity().as_str().into() })`));
  assert(source.includes(`semio_s_artifact_stdio_${artifact}::native_codecs()`));
  rows.push({ pluginId, dependsOn: ["stdio"], activationEvents: ["on-artifact-kind:" + schema.id] });
}
assert(!readFileSync(new URL("🔤️text/🦀️.rs", hub), "utf8").includes("semio_s_artifact_stdio_csv::"));
const catalog = { plugins: claimOwnedArtifactKinds(rows), extensions: [] } as never;
for (const [kind, id] of [["s.stdio.jpg", "stdio-image"], ["s.stdio.mp4", "stdio-video"], ["s.stdio.csv", "stdio-office"]]) {
  assert.equal(artifactKindActivationOwner(catalog, kind), id);
}
console.log("PASS current JPG, MP4, CSV source activations select family owners");
