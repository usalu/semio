/** 📐️ The projected triangles of the solids of one body shape, placed as the evaluation places them, for shapely to unite one by one. */
import { readFileSync, writeFileSync } from "node:fs";
const S = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage";
const { evaluate } = await import(`${S}/🔨️modules/🧮️evaluation/🟦️.ts`);
const { copyMesh, repeatMaps, posedFrames } = await import(`${S}/🔨️modules/🧊️volume/🥽️posed/🟦️.ts`);
const { qualityOf } = await import(`${S}/🔨️modules/🧊️volume/⏱️job/🟦️.ts`);
const { CAMERAS } = await import(`${S}/🔨️modules/🔭️multiview/🟦️.ts`).catch(async () => await import(`${S}/🔨️modules/🎨️depiction/🔭️views/🟦️.ts`));
const out: Record<string, number[][][]> = {};
for (const spec of process.argv.slice(3)) {
  const [id, scale, view, shapeId] = spec.split(" ");
  const asset = JSON.parse(readFileSync(`${S}/🗂️catalog/${id}/🔣️.json`, "utf8")).asset;
  const denominator = Number(scale!.split(":")[1]);
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator } });
  const shape = state.shapes[view!].find((e: any) => e.shape.id === shapeId).shape;
  const posed = posedFrames(asset, state.bones);
  const axis = ({ axis, sign }: any) => (p: any) => sign * p[axis];
  const [px, py] = [axis(CAMERAS[view!].paperX), axis(CAMERAS[view!].paperUp)];
  const triangles: number[][][] = [];
  for (const name of shape.of) {
    const solid = asset.volumes[`${denominator}`].body.find((s: any) => s.id === name);
    const { positions, indices } = copyMesh(solid, qualityOf(asset));
    const f = posed(solid);
    for (const { a, b } of solid.repeat === undefined ? [{ a: [1, 0, 0, 0, 1, 0, 0, 0, 1], b: [0, 0, 0] }] : repeatMaps(solid.repeat)) {
      const at = (i: number) => {
        const l = [0, 1, 2].map((d) => a[3 * d] * positions[3 * i] + a[3 * d + 1] * positions[3 * i + 1] + a[3 * d + 2] * positions[3 * i + 2] + b[d]);
        const w = { x: 0, y: 0, z: 0 } as any;
        for (const k of ["x", "y", "z"]) w[k] = f.o[k] + l[0]! * f.u[k] + l[1]! * f.v[k] + l[2]! * f.w[k];
        return [px(w), py(w)];
      };
      for (let t = 0; t < indices.length; t += 3) triangles.push([at(indices[t]), at(indices[t + 1]), at(indices[t + 2])]);
    }
  }
  out[spec] = triangles;
}
writeFileSync(process.argv[2]!, JSON.stringify(out));
