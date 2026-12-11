/** 🧾️ Admit only a current-source Layout and source-cut WGPU publication. */
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { verifyLayoutPublication } from "./layout-publication-proof.mjs";
import { verifyExactCurrentSources } from "./layout-exact-current-gate.mjs";
import { PAGE_DRAWING_COMPONENT_SOURCES } from "./layout-page-drawing-sources.mjs";
import { verifyWgpuRendererObservation } from "./wgpu-renderer-current-proof.mjs";

const root = resolve(fileURLToPath(new URL("../../../../../../..", import.meta.url)));
const [sourceRoot, rendererSourceRoot, observationPath, rendererSha, moduleProofPath, glueSha] = process.argv.slice(2);
assert.ok(sourceRoot && rendererSourceRoot && observationPath && rendererSha && moduleProofPath && glueSha, "current WGPU gate requires Layout and renderer source roots, renderer observation, renderer and glue digests and module proof");
const moduleRoot = join(root, ".cache/b/p/m/browser/prototype/modules/📏️layout");
const layout = verifyLayoutPublication(moduleRoot, sourceRoot, "current");
verifyExactCurrentSources(JSON.parse(readFileSync(join(moduleRoot, "🧾️sources.json"))).rows, root, PAGE_DRAWING_COMPONENT_SOURCES);
const moduleProof = JSON.parse(readFileSync(moduleProofPath));
for (const [name, sha] of Object.entries(moduleProof)) assert.equal(layout.files[name], sha, `current Layout module proof ${name}`);
const sceneInput = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/⌨️scene-input/🦀️.rs";
const renderer = verifyWgpuRendererObservation(JSON.parse(readFileSync(observationPath)), root, resolve(rendererSourceRoot), rendererSha, [sceneInput]);
assert.equal(renderer.glue, glueSha, "current WGPU glue digest");
process.stdout.write(JSON.stringify(renderer));
