/** 🧊️ The structure digests of the GLB and FBX exports of the sample figure: per pose the byte length, SHA-256 and glTF counts, per clip the byte length, SHA-256, the FBX object counts and the notices, as language-agnostic vectors under `🧫️fixtures/🧊️model-digests`.
 *
 * The subject writes every file with the owned encoder and digests it; the oracle answers with the recorded vector and with the verdict of the Khronos `gltf-validator`, three's `GLTFLoader` and `FBXLoader` and assimp (`assimpjs`) on the bytes the encoder wrote.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { fbxName } from "../../🔨️modules/📤️export/🗿️model/🟦️.ts";
import { writeFbxDetailed } from "../../🔨️modules/📤️export/🎬️fbx/🟦️.ts";
import { writeGlb } from "../../🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { authoredScales } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { checkFbx, checkGlb, expectedScenes } from "../🧊️model-catalog/🔍️oracles/🟦️.ts";
import { fixture } from "../🧰️support/🧰️.ts";
import { DIGEST_VIEWS, type Digests, fbxDigestOf, glbDigestOf } from "../🧰️support/🧊️digests/🟦️.ts";
import { scaledFigure } from "../🧰️support/🧊️volumes/🟦️.ts";

const vectors = fixture<Digests>("🧊️model-digests");
const asset = scaledFigure();
const poses = asset.poses.filter((p) => p.key !== true).map((p) => p.id);
const fbxCases = asset.clips.flatMap((clip) => authoredScales(asset.volumes).flatMap((scale) => DIGEST_VIEWS.map((view) => [fbxName(asset.id, clip.id, scale, view, "realistic"), clip, scale, view] as const)));
const CLEAN = { findings: [] as string[], errors: 0, warnings: 0 };

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "vectors-cover": {
      subject: () => ({ projection: { glb: [...poses].sort(), fbx: fbxCases.map(([name]) => name).sort() } }),
      oracle: () => ({ projection: { glb: Object.keys(vectors.glb).sort(), fbx: Object.keys(vectors.fbx).sort() } }),
    },
    "pose-glb": {
      subject: async () => {
        const rows: Record<string, unknown> = {};
        for (const pose of poses) rows[pose] = { digest: glbDigestOf(await writeGlb(asset, { style: "realistic", pose })), ...CLEAN };
        return { projection: rows };
      },
      oracle: async () => {
        const rows: Record<string, unknown> = {};
        for (const pose of poses) {
          const report = await checkGlb(await writeGlb(asset, { style: "realistic", pose }), `${pose}.glb`, pose, expectedScenes(asset));
          rows[pose] = { digest: vectors.glb[pose], findings: report.findings.map((f) => `${f.check} ${f.item}: ${f.message}`), errors: report.facts.errors, warnings: report.facts.warnings };
        }
        return { projection: rows };
      },
    },
    "clip-fbx": {
      subject: async () => {
        const rows: Record<string, unknown> = {};
        for (const [name, clip, scale, view] of fbxCases) rows[name] = { digest: fbxDigestOf(await writeFbxDetailed(asset, { style: "realistic", clip: clip.id, scale, view })), findings: [] };
        return { projection: rows };
      },
      oracle: async () => {
        const rows: Record<string, unknown> = {};
        for (const [name, clip, scale, view] of fbxCases) {
          const result = await writeFbxDetailed(asset, { style: "realistic", clip: clip.id, scale, view });
          const report = await checkFbx(result.bytes, name, { clip: clip.id, durationS: clip.durationS, fps: clip.fps, bones: asset.rig.bones.map((b) => b.id) });
          rows[name] = { digest: vectors.fbx[name], findings: report.findings.map((f) => `${f.check} ${f.item}: ${f.message}`) };
        }
        return { projection: rows };
      },
    },
  },
});
