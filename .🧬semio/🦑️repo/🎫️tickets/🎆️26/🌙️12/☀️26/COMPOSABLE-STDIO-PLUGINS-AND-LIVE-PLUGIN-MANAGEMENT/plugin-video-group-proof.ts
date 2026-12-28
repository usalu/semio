import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";

const workspace = new URL("../../../../../../../", import.meta.url);
const root = new URL("🌎️hub/🧩️compositions/🎞️animate/", workspace);
const source = await readFile(new URL("🦀️.rs", root), "utf8");
const descriptorBytes = await readFile(new URL("🧩️component/🔣️.json", root));
const descriptor = JSON.parse(descriptorBytes.toString("utf8"));
const published = process.argv.includes("--published");
const expectedTag = "video";
const acceptsTag = new Ajv().compile({ type: "string", maxLength: 256, pattern: "^[a-z0-9]+(?:-[a-z0-9]+)*$" });
assert(acceptsTag(expectedTag));
assert.equal(descriptor.manifest.pluginId, "animate");
assert(descriptor.capabilityRequests.some((request: { id: string; scope: string }) => request.id === "media.video-render" && request.scope === "plugin"));
assert(descriptor.manifest.apps.some((app: { role: string; dialect: { artifactKind: string } }) => app.role === "editor" && app.dialect.artifactKind === "s.animate.presentation"));
assert.match(source, /CapabilityId\(MEDIA_VIDEO_RENDER_CAPABILITY\.into\(\)\)/u);
assert.match(source, /PluginBuilder::<_, AnimateApps>::new\("animate"\)[\s\S]*?\.tags\(\["video"\]\)/u, "Animate must declare the shared video tag");
if (published) {
  const { verifySemanticDescriptorPairBytesV1 } = await import(new URL("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts", workspace).href);
  const packed = await readFile(new URL("🧩️component/🛂️.descriptor.semio", root));
  assert.equal(verifySemanticDescriptorPairBytesV1(descriptorBytes, packed).pluginId, "animate");
  assert(descriptor.manifest.tags?.includes(expectedTag), "Animate must publish the shared video tag");
}
console.log("Verified the " + (published ? "published" : "authored") + " video tag for Animate's MP4 export plugin");
