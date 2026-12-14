/** Timer profile of the oracle stages on the files of one asset: bun profile3.ts <asset-id> */
import { assetPathsFromFiles, readStreamedAsset } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { writeFbxViews } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { writeGlbDetailed } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { writeModel } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🗿️model/🟦️.ts";
import { authoredScales } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
import { checkFbx, checkModelText, glbFacts, expectedScenes, contactSurfaces, schemaErrors } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts";
import { loadFbx, loadGlb, validateGlb } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧊️.ts";
import { validateModel } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts";
const here = new URL("../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧊️model-catalog/🔍️oracles/🟦️.ts", import.meta.url).pathname;
const viaOracle = (name: string) => import(Bun.resolveSync(name, decodeURIComponent(here)));
const { NodeIO } = await viaOracle("@gltf-transform/core");
const { KHRMeshQuantization } = await viaOracle("@gltf-transform/extensions");

const id = process.argv[2]!;
const lap = async <T>(label: string, f: () => Promise<T> | T): Promise<T> => {
  const t = performance.now();
  const r = await f();
  console.log(`${label.padEnd(40)} ${((performance.now() - t) / 1000).toFixed(2)} s`);
  return r;
};
const entry = (await assetPathsFromFiles()).find((e) => e.folder === id)!;
const { asset } = await readStreamedAsset(entry);
const clip = asset.clips[0]!;
for (const scale of authoredScales(asset.volumes)) {
  const fbx = (await lap(`writeFbx 1:${scale}`, () => writeFbxViews(asset, { style: "realistic", clip: clip.id, scale, views: ["light-solid"] })))[0]!.result;
  console.log("  bytes", fbx.bytes.length, "triangles", fbx.triangles);
  await lap("  three FBXLoader", () => loadFbx(fbx.bytes));
  const root: any = loadFbx(fbx.bytes);
  await lap("  three tracks finite", () => { for (const track of root.animations[0].tracks) Array.from(track.values).every(Number.isFinite) && Array.from(track.times).every(Number.isFinite); });
  const assimp: any = await lap("  assimp module", async () => (await viaOracle("assimpjs")).default());
  await lap("  assimp convert", async () => {
    const list = new assimp.FileList();
    list.AddFile("model.fbx", fbx.bytes);
    const result = assimp.ConvertFileList(list, "assjson");
    const text = new TextDecoder().decode(result.GetFile(0).GetContent());
    console.log("  assjson chars", text.length);
    const scene = await lap("  assimp JSON.parse", () => JSON.parse(text));
    await lap("  assimp keys flatMap+every", () => { const keys = scene.animations[0].channels.flatMap((c: any) => [...c.positionkeys, ...c.rotationkeys, ...c.scalingkeys]); return keys.every(([t, v]: any) => Number.isFinite(t) && v.every(Number.isFinite)); });
    result.delete(); list.delete();
  });
  await lap("  checkFbx whole", () => checkFbx(fbx.bytes, "x", { clip: clip.id, durationS: clip.durationS, fps: clip.fps, bones: asset.rig.bones.map((b) => b.id) }));
}
const pose = asset.poses.find((p) => p.key !== true)!;
const glb = await lap("writeGlb", () => writeGlbDetailed(asset, { style: "realistic", pose: pose.id }));
console.log("  glb bytes", glb.bytes.length);
await lap("  validateGlb", () => validateGlb(glb.bytes, "x.glb"));
await lap("  glbFacts", () => glbFacts(glb.bytes));
await lap("  gltf-transform read", () => new NodeIO().registerExtensions([KHRMeshQuantization]).readBinary(glb.bytes));
await lap("  three GLTFLoader", () => loadGlb(glb.bytes));
const text = await lap("writeModel clip", () => writeModel(asset, { style: "realistic", clip: clip.id }));
console.log("  model chars", text.length);
const doc = await lap("  JSON.parse", () => JSON.parse(text));
await lap("  ajv schemaErrors", () => schemaErrors(doc));
await lap("  validateModel", () => validateModel(doc));
await lap("  checkModelText whole", () => checkModelText(text, "x", asset.rig.bones.map((b) => b.id), clip.id, expectedScenes(asset)));
