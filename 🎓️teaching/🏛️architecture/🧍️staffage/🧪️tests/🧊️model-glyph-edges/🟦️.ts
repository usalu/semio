/** 🧊️ The feature edges of glyphs: the outline of a force arrow, moment arc or of a tube end, arrow head or puff of the air flow is visible exactly in the variants in which its surface is visible, never under another view; the flow shows in the thermal variant only.
 *
 * THE REFERENCES are the Khronos `gltf-validator` (no error, no warning), three's `GLTFLoader` (the parsed glTF the viewers read) and the kernel's solid provenance (`Primitive.solids`) that names which solid each primitive belongs to.
 * The subject states what the contract claims for each asset, the oracle decides by reading the bytes of the owned writer with the references.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { defineTestAdapter } from "@semio-tech/framework/test/adapter";
import { writeGlb } from "../../🔨️modules/📤️export/🧊️glb/🟦️.ts";
import { type GlbJson, visibleGlyphs } from "../🧊️model-catalog/🔍️oracles/🟦️.ts";
import { catalogAssetsWithVolume, loadGlb, sampleFigure, validateGlb } from "../🧰️support/🧊️.ts";

const assets = [sampleFigure(), ...catalogAssetsWithVolume(["cantilever-balcony", "electric-fan-heater", "tied-canopy"])];
const bytesOf = (asset: (typeof assets)[number]) => writeGlb(asset, { style: "realistic", pose: asset.poses.find((p) => p.key !== true)!.id, scales: [50] });

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "glb-valid": {
      subject: () => ({ projection: Object.fromEntries(assets.map((asset) => [asset.id, []])) }),
      oracle: async () => {
        const rows: Record<string, unknown> = {};
        for (const asset of assets) rows[asset.id] = (await validateGlb(await bytesOf(asset), `${asset.id}.glb`)).messages;
        return { projection: rows };
      },
    },
    "no-hidden-outline": {
      subject: () => ({ projection: Object.fromEntries(assets.map((asset) => [asset.id, { glyphsSeen: true, outlineWithoutSurface: [], thermalFlowShown: asset.id === sampleFigure().id ? true : null, hiddenFlow: [], emitter: [], edgeLines: true }])) }),
      oracle: async () => {
        const rows: Record<string, unknown> = {};
        for (const asset of assets) {
          const { parser } = await loadGlb(await bytesOf(asset));
          const json = parser.json as GlbJson;
          const visible = visibleGlyphs(json);
          const flowOf = (variant: string): string[] => [...(visible[variant]?.triangles ?? [])].filter((solid) => solid.includes("-flow-"));
          rows[asset.id] = {
            glyphsSeen: Object.values(visible).reduce((sum, entry) => sum + entry.triangles.size, 0) > 0,
            outlineWithoutSurface: Object.entries(visible).flatMap(([variant, entry]) => [...entry.lines].filter((solid) => !entry.triangles.has(solid)).map((solid) => `${variant}: ${solid}`)),
            thermalFlowShown: asset.id === sampleFigure().id ? flowOf("thermal").length > 0 : null,
            hiddenFlow: Object.keys(visible).filter((variant) => variant !== "thermal" && flowOf(variant).length > 0),
            emitter: Object.values(visible).flatMap((entry) => [...entry.triangles, ...entry.lines]).filter((solid) => /emitter/u.test(solid)),
            edgeLines: json.meshes.flatMap((m: { primitives: { mode?: number }[] }) => m.primitives).filter((p: { mode?: number }) => p.mode === 1).length > 0,
          };
        }
        return { projection: rows };
      },
    },
  },
});
