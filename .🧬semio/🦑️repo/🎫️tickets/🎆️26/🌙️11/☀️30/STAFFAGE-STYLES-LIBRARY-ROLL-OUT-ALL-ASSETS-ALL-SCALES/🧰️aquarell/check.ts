/** 🩺 Checks aquarell renditions at every scale they hold: `validateRendition` (bones, swatches, hatches, materials, kernel volume validators, 2D and 3D envelope), with the proposed pens patched in where the registry has none yet, and prints counts and envelopes per scale.
 *
 * Run: `repo capacity run --memory=1500 --cpu=1 -- <bun> check.ts <slug> …`; nothing is written. Exit code 1 when a rendition has issues.
 */
import { aquarell, assetOf, load } from "./common.ts";

const { validateRendition } = await load("🔨️modules/🗂️catalog/🎭️styles/🟦️.ts");
const { evaluate } = await load("🔨️modules/🧮️evaluation/🟦️.ts");
const { restBounds, boundsDeviation } = await load("🔨️modules/🧊️volume/📦️bounds/🟦️.ts");
const { style, patched } = await aquarell();
if (patched.length > 0) console.log(`registry lacks pens for ${patched.join(", ")}: proposed pens patched in memory`);
let failed = 0;
for (const slug of process.argv.slice(2)) {
  const { asset, rendition } = await assetOf(slug);
  const issues = validateRendition(asset, style, rendition) as { path: string; code: string; message: { en: string } }[];
  console.log(`== ${slug}: ${issues.length} issue(s)`);
  for (const issue of issues.slice(0, 30)) console.log(`   ✗ ${issue.code} ${issue.path}: ${issue.message.en.slice(0, 260)}`);
  if (issues.length > 0) failed += 1;
  for (const [scale, representation] of Object.entries(rendition.representations) as [string, any][]) {
    const denominator = Number(scale);
    const real = asset.representations[scale];
    if (real?.status !== "authored") continue;
    const box = (geometry: any, view: string): number[] => {
      const derived = { ...asset, representations: { ...asset.representations, [scale]: { ...real, geometry } } };
      const points = evaluate(derived, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } }).shapes[view].filter((shape: any) => shape.shape.role !== "ground").flatMap((shape: any) => shape.rings.flat());
      return [Math.min(...points.map((p: any) => p.x)), Math.min(...points.map((p: any) => p.y)), Math.max(...points.map((p: any) => p.x)), Math.max(...points.map((p: any) => p.y))];
    };
    const cells = ["elevation", "front", "plan"].map((view) => {
      const a = box(representation.geometry, view);
      const b = box(real.geometry, view);
      const deviation = Math.max(Math.abs(a[0]! - b[0]!) / (b[2]! - b[0]!), Math.abs(a[2]! - b[2]!) / (b[2]! - b[0]!), Math.abs(a[1]! - b[1]!) / (b[3]! - b[1]!), Math.abs(a[3]! - b[3]!) / (b[3]! - b[1]!));
      const shapes = representation.geometry[view];
      return `${view} ${shapes.filter((shape: any) => shape.role !== "ground").length}+${shapes.filter((shape: any) => shape.role === "ground").length} [${a.map((c) => c.toFixed(3)).join(" ")}] real [${b.map((c) => c.toFixed(3)).join(" ")}] ${(deviation * 100).toFixed(1)} %`;
    });
    const volume = rendition.volumes?.[scale];
    const realVolume = asset.volumes?.[scale];
    let body = "no volume";
    if (volume !== undefined && realVolume?.status === "authored") {
      try {
        const a = restBounds(asset, volume.body, denominator);
        const b = restBounds(asset, realVolume.body, denominator);
        body = `solids ${volume.body.length} rest [${[...a.min, ...a.max].map((c: number) => c.toFixed(3)).join(" ")}] real [${[...b.min, ...b.max].map((c: number) => c.toFixed(3)).join(" ")}] dev z/y/x ${boundsDeviation(a, b).map((d: number) => `${(d * 100).toFixed(1)} %`).join(" / ")}`;
      } catch (error) {
        body = `solids ${volume.body.length}, not measurable: ${(error as Error).message}`;
      }
    }
    console.log(`   1:${scale}\n     ${cells.join("\n     ")}\n     ${body}`);
  }
}
process.exit(failed === 0 ? 0 : 1);
