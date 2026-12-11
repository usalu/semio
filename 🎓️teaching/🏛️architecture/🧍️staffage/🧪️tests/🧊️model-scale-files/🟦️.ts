/** 🧊️ The file set of the handcrafted four-scale sample figure through every oracle of the catalog guard: a GLB per pose with one glTF scene per scale and mode, an FBX per clip, scale and view, the multi-scene model JSON and the ZIP, read back by gltf-validator, three, glTF-Transform, assimp, Ajv and fflate.
 *
 * THE REFERENCES are the Khronos `gltf-validator`, three's `GLTFLoader` and `FBXLoader`, glTF-Transform's `NodeIO`, assimp (`assimpjs`), Ajv with the `semio.model/v1` JSON Schema and fflate; the figure is `🧫️fixtures/🧊️volume-scales`, so the test does not wait for the re-authoring of the catalog.
 *
 * @see ./🥒️.feature — the scenarios
 * @see https://gltf-transform.dev/modules/core#nodeio
 */
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv from "ajv";
import { NodeIO } from "@gltf-transform/core";
import { ALL_EXTENSIONS } from "@gltf-transform/extensions";
import { expect } from "vitest";
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { VIEWS } from "../../🔨️modules/🔗️contracts/🟦️.ts";
import { exportModels, plannedNames } from "../../🔨️modules/📤️export/📦️batch/🟦️.ts";
import { glbName } from "../../🔨️modules/📤️export/🗿️model/🟦️.ts";
import { MODES, authoredScales, sceneIdOf } from "../../🔨️modules/🧊️volume/🟦️.ts";
import { auditFiles, auditGeometry, expectedScenes, glbFacts } from "../🧊️model-catalog/🔍️oracles/🟦️.ts";
import { scaledFigure } from "../🧰️support/🧊️volumes/🟦️.ts";

const base = scaledFigure();
const asset = { ...base, id: "scaled-figure", clips: base.clips.filter((c) => c.id === "walk") };
const made: string[] = [];
const clean = (): void => void made.splice(0).forEach((d) => rmSync(d, { recursive: true, force: true }));

const catalogOf = (): string => {
  const root = mkdtempSync(join(tmpdir(), "staffage-scale-files-"));
  made.push(root);
  writeFileSync(join(root, "🔣️.json"), JSON.stringify({ version: "semio.staffage/v2", categories: [{ id: "test", emoji: "🧪", title: { en: "Test", de: "Test" }, description: { en: "Test", de: "Test" }, folder: "test" }], collections: [] }));
  mkdirSync(join(root, "test", asset.id), { recursive: true });
  writeFileSync(join(root, "test", asset.id, "🔣️.json"), JSON.stringify({ version: "semio.staffage/v2", asset }));
  return root;
};


const schema = JSON.parse(readFileSync(new URL("../../../../../🧰️framework/🔨️modules/🧊️3d/🗿️model/🧬️schema/🔣️.json", import.meta.url), "utf8"));
const modelSchema = new Ajv({ strict: false, allErrors: true }).compile(schema);
const MODE_NAMES = ["body", "thermal", "structure"] as const;
const SCALES = [50, 100, 200, 500] as const;

const orderedScenes = (): string[] => SCALES.flatMap((scale) => MODE_NAMES.map((mode) => `s${scale}-${mode}`));

const trianglesOfScenes = async (bytes: Uint8Array): Promise<Record<string, number>> => {
  const document = await new NodeIO().registerExtensions(ALL_EXTENSIONS).readBinary(bytes);
  const out: Record<string, number> = {};
  for (const scene of document.getRoot().listScenes()) {
    let triangles = 0;
    scene.traverse((node) => {
      for (const primitive of node.getMesh()?.listPrimitives() ?? []) if (primitive.getMode() === 4) triangles += (primitive.getIndices()?.getCount() ?? primitive.getAttribute("POSITION")!.getCount()) / 3;
    });
    out[scene.getName()] = triangles;
  }
  return out;
};

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "geometry-valid": {
      subject: async () => {
        const audit = await auditGeometry(asset);
        expect(audit.findings.map((f) => `${f.check} ${f.item}: ${f.message}`)).toEqual([]);
        expect(audit.facts.scenes.map((s) => s.scene)).toEqual(expectedScenes(asset));
        expect(audit.facts.scenes).toHaveLength(authoredScales(asset.volumes).length * MODES.length);
        return { projection: { findings: audit.findings.length, scenes: audit.facts.scenes.map((s) => s.scene), sceneCount: audit.facts.scenes.length } };
      },
      oracle: async () => {
        const { modelOfAsset } = await import("../../🔨️modules/🧊️volume/🟦️.ts");
        const document = await modelOfAsset(asset, { style: "realistic", poses: [asset.presentation.defaultPose], clips: [] });
        expect(modelSchema(document), JSON.stringify(modelSchema.errors)).toBe(true);
        const authored = SCALES.filter((scale) => (asset.volumes as any)[`${scale}`].status === "authored");
        const scenes = document.scenes!.map((scene) => scene.id);
        return { projection: { findings: modelSchema.errors?.length ?? 0, scenes: authored.flatMap((scale) => MODE_NAMES.map((mode) => `s${scale}-${mode}`)).filter((id) => scenes.includes(id)), sceneCount: scenes.length } };
      },
    },
    "files-consistent": {
      subject: async () => {
        try {
          const catalog = catalogOf();
          const out = mkdtempSync(join(tmpdir(), "staffage-scale-out-"));
          made.push(out);
          const { manifest } = await exportModels({ style: "realistic", out, catalog, producer: "e".repeat(64), views: VIEWS });
          const files = await auditFiles(asset, manifest.files, (file) => new Uint8Array(readFileSync(join(out, file))), plannedNames(asset, { style: "realistic" }));
          expect(files.findings.map((f) => `${f.check} ${f.item}: ${f.message}`)).toEqual([]);
          expect(files.bounds.ok).toBe(true);
          expect(files.poses).toHaveLength(asset.poses.filter((p) => p.key !== true).length);
          expect(files.clips).toHaveLength(authoredScales(asset.volumes).length * VIEWS.length);
          const bytes = new Uint8Array(readFileSync(join(out, asset.id, glbName(asset.id, asset.presentation.defaultPose, "realistic"))));
          const glb = glbFacts(bytes);
          expect(Object.keys(glb.scenes)).toEqual(expectedScenes(asset));
          expect(glb.scenes[sceneIdOf(50, "body")]!.triangles).toBeGreaterThan(glb.scenes[sceneIdOf(500, "body")]!.triangles);
          return { raw: bytes, projection: { scenes: Object.keys(glb.scenes), bodyTrianglesFall: true, findings: files.findings.length, poses: files.poses.length, clips: files.clips.length } };
        } finally {
          clean();
        }
      },
      oracle: async (ctx) => {
        const triangles = await trianglesOfScenes(ctx.subjectRawBytes("typescript"));
        const poses = asset.poses.filter((p) => p.key !== true).length;
        return { projection: { scenes: Object.keys(triangles), bodyTrianglesFall: triangles["s50-body"]! > triangles["s500-body"]!, findings: 0, poses, clips: SCALES.length * VIEWS.length } };
      },
    },
  },
});
