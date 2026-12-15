/** 👀️ Draws a clip of a person as stick figures to judge the motion by eye: `bun look.ts --file <asset json> --clip <id> --out <svg> [--frames 12]`. One row from the side (the world, so planted feet stay), one row from the front (each frame beside the last); the centre of pressure the body asks for is a red tick on the ground, the loaded patches are green bars, the centre of mass a blue dot.
 *
 * @see ./gait.ts — `measure` */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { measure } from "./gait.ts";

if (import.meta.main) {
  const { values } = parseArgs({ options: { file: { type: "string" }, clip: { type: "string" }, out: { type: "string" }, frames: { type: "string", default: "12" } } });
  const asset = (JSON.parse(readFileSync(values.file!, "utf8")) as AssetDocument).asset, clip = asset.clips.find((candidate) => candidate.id === values.clip)!;
  const n = Number(values.frames), scale = 260, height = asset.dimensions.heightM * 1.15;
  const parts: string[] = [];
  const line = (x1: number, y1: number, x2: number, y2: number, stroke: string, width = 2): void => void parts.push(`<line x1="${x1.toFixed(1)}" y1="${y1.toFixed(1)}" x2="${x2.toFixed(1)}" y2="${y2.toFixed(1)}" stroke="${stroke}" stroke-width="${width}" stroke-linecap="round"/>`);
  const span = (clip.advanceM ?? 0) + 1.2, sideWidth = span * scale + 60, row = height * scale + 40;
  for (let i = 0; i < n; i++) {
    const t = (clip.durationS * i) / n + 0.0125, m = measure(asset, clip.id, t), state = m.state;
    const shade = `hsl(${Math.round((300 * i) / n)} 60% 40%)`;
    const frontX = 80 + i * ((sideWidth - 100) / n);
    for (const bone of Object.values(state.bones) as { frame: { o: { z: number } }; origin: { x: number; y: number }; tip: { x: number; y: number; z: number } }[]) {
      line(40 + (bone.origin.x + 0.4) * scale, row - 20 - bone.origin.y * scale, 40 + (bone.tip.x + 0.4) * scale, row - 20 - bone.tip.y * scale, shade, 1.5);
      line(frontX + bone.frame.o.z * scale, 2 * row - 20 - bone.origin.y * scale, frontX + bone.tip.z * scale, 2 * row - 20 - bone.tip.y * scale, shade, 1.5);
    }
    for (const id of state.contacts) {
      const a = state.anchors[id]!, half = (a.anchor.footprintLengthM ?? 0) / 2, wide = (a.anchor.footprintWidthM ?? 0) / 2;
      line(40 + (a.at.x - half + 0.4) * scale, row - 16 + (i % 4) * 3, 40 + (a.at.x + half + 0.4) * scale, row - 16 + (i % 4) * 3, "green", 2);
      line(frontX + (a.z - wide) * scale, 2 * row - 16, frontX + (a.z + wide) * scale, 2 * row - 16, "green", 2);
    }
    line(40 + (m.cop.x + 0.4) * scale, row - 22, 40 + (m.cop.x + 0.4) * scale, row - 6, m.balance?.cause ? "red" : "black", 2);
    line(frontX + m.cop.z * scale, 2 * row - 22, frontX + m.cop.z * scale, 2 * row - 6, m.balance?.cause ? "red" : "black", 2);
    parts.push(`<circle cx="${(40 + (m.com.x + 0.4) * scale).toFixed(1)}" cy="${(row - 20 - m.com.y * scale).toFixed(1)}" r="3" fill="blue"/><circle cx="${(frontX + m.com.z * scale).toFixed(1)}" cy="${(2 * row - 20 - m.com.y * scale).toFixed(1)}" r="3" fill="blue"/>`);
    parts.push(`<text x="${frontX - 20}" y="${row + 14}" font-size="11">${t.toFixed(3)}</text>`);
  }
  line(0, row - 20, sideWidth, row - 20, "#888", 1);
  line(0, 2 * row - 20, sideWidth, 2 * row - 20, "#888", 1);
  writeFileSync(values.out!, `<svg xmlns="http://www.w3.org/2000/svg" width="${sideWidth}" height="${2 * row}" viewBox="0 0 ${sideWidth} ${2 * row}"><rect width="100%" height="100%" fill="white"/>${parts.join("")}</svg>`);
  console.log(`drawn ${values.out}`);
}
