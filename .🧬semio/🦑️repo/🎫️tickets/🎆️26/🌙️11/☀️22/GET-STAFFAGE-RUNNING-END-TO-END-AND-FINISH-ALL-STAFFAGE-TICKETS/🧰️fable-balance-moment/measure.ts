/** 🔬️ Moment measurement of assets with the geometry behind every failing instant: the centre of mass, the point where the ground force must act (zero-moment point on the plane of the patches) and the loaded patches.
 *
 * `bun measure.ts [--samples 9] [--all] [--file <asset json>] [--clip <id>] <asset id>…` — `--all` prints passing instants too.
 *
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts — the rule */
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import type { Asset, AssetDocument } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";
import { DEFAULT_CATALOG_ROOT, assetPathsFromFiles } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { balanceInstants } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts";
import { momentBalanceOf, momentInstants } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts";

/** 📍️ The zero-moment point of a solved instant on the plane `y = groundY`: where the ground force must act so that it gives the moment about the centre of mass with no free moment about the tangents. */
export function zeroMomentPoint(structure: ReturnType<typeof solveStructure>, groundY: number): { x: number; z: number; yawNm: number; ryN: number; rxN: number; rzN: number } {
  const c = structure.centreOfMass;
  let fx = 0, fy = 0, fz = 0, mx = 0, my = 0, mz = 0;
  for (const f of [...structure.segmentWeights, ...structure.inertialForces, ...structure.applied]) {
    const [ax, ay, az] = [f.at.x - c.x, f.at.y - c.y, f.z - c.z];
    fx += f.fxN; fy += f.fyN; fz += f.fzN;
    mx += ay * f.fzN - az * f.fyN + f.mxNm; my += az * f.fxN - ax * f.fzN + f.myNm; mz += ax * f.fyN - ay * f.fxN + f.mzNm;
  }
  const [rx, ry, rz, Mx, My, Mz] = [-fx, -fy, -fz, -mx, -my, -mz];
  const dy = groundY - c.y;
  const dz = (dy * rz - Mx) / ry, dx = (Mz + dy * rx) / ry;
  return { x: c.x + dx, z: c.z + dz, yawNm: My - (dz * rx - dx * rz), ryN: ry, rxN: rx, rzN: rz };
}

if (import.meta.main) {
  const { values, positionals } = parseArgs({ allowPositionals: true, options: { samples: { type: "string", default: "9" }, all: { type: "boolean", default: false }, file: { type: "string" }, clip: { type: "string" }, gate: { type: "boolean", default: false } } });
  const paths = values.file ? [{ path: values.file, folder: "" }] : (await assetPathsFromFiles(DEFAULT_CATALOG_ROOT)).filter((entry) => positionals.includes(entry.folder));
  for (const entry of paths) {
    const asset: Asset = (JSON.parse(readFileSync(entry.path, "utf8")) as AssetDocument).asset;
    for (const clip of asset.clips) {
      if (values.clip && clip.id !== values.clip) continue;
      const times = values.gate ? balanceInstants(clip, Number(values.samples)) : [...new Set([...momentInstants(clip, Number(values.samples)), ...balanceInstants(clip, Number(values.samples))])].sort((a, b) => a - b);
      const rows: string[] = [];
      let failing = 0, judged = 0, worst = 0;
      for (const timeS of times) {
        const physical = evaluate(asset, { kind: "clip", clip: clip.id, timeS });
        const structure = solveStructure(physical);
        const balance = momentBalanceOf(asset, timeS, physical, structure);
        if (balance === null) { if (values.all) rows.push(`  --   ${timeS.toFixed(4)} not judged (contacts ${physical.contacts.join(",")})`); continue; }
        judged++;
        if (balance.cause) { failing++; worst = Math.max(worst, balance.normNm); }
        if (!balance.cause && !values.all) continue;
        const ids = [...new Set([...physical.contacts, ...asset.structure.supports])].filter((id) => physical.anchors[id]);
        const groundY = ids.length ? ids.reduce((sum, id) => sum + physical.anchors[id]!.at.y, 0) / ids.length : 0;
        const zmp = zeroMomentPoint(structure, groundY);
        const c = structure.centreOfMass;
        rows.push(`  ${balance.cause ? "FAIL" : "ok  "} ${timeS.toFixed(4)} ${(balance.cause ?? "").padEnd(8)} ${balance.normNm.toFixed(2)} (roll ${balance.mxNm.toFixed(1)} yaw ${balance.myNm.toFixed(1)} pitch ${balance.mzNm.toFixed(1)}) com ${c.x.toFixed(3)},${c.y.toFixed(3)},${c.z.toFixed(3)} zmp ${zmp.x.toFixed(3)},${zmp.z.toFixed(3)} yaw ${zmp.yawNm.toFixed(1)} R ${zmp.rxN.toFixed(0)},${zmp.ryN.toFixed(0)},${zmp.rzN.toFixed(0)} | ${ids.map((id) => { const a = physical.anchors[id]!; return `${id}@${a.at.x.toFixed(3)},${a.at.y.toFixed(3)},${a.z.toFixed(3)}[${a.anchor.footprintLengthM ?? 0}x${a.anchor.footprintWidthM ?? 0} n${a.anchor.normalDeg ?? 90} mu${a.anchor.frictionCoefficient ?? 0.5} ${a.anchor.support ?? a.anchor.kind}]`; }).join(" ")}`);
      }
      console.log(`${failing ? "✗" : "✓"} ${asset.id} ${clip.id}: ${failing}/${judged} of ${times.length} instants, worst ${worst.toFixed(2)} N·m, tolerance ${(solveStructure(evaluate(asset, { kind: "clip", clip: clip.id, timeS: 0 })).totalMassKg * asset.structure.gravityMS2 * 1e-3).toFixed(3)}, dur ${clip.durationS} loop ${clip.loop} root ${clip.rootMotion} keys ${clip.keys.length}`);
      for (const row of rows) console.log(row);
    }
  }
}
