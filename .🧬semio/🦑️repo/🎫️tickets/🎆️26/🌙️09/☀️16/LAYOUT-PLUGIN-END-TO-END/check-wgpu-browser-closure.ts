/** 🧪️ Projects all WGPU browser entries from the canonical schema without publishing. */
import { renderWgpuPackageArtifacts } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📽️projection/🟦️.ts";
const result = await renderWgpuPackageArtifacts(process.argv[2]);
console.log(`Projected ${result.nodes.length} artifacts from ${result.inputs.length} source inputs`);
