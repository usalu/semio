/** 📏️ Per-pose structural residuals, reactions, support moments and deflections of published houses: `bun residuals.ts <slug>…`.
 * @see ../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts */
import { readFileSync } from "node:fs";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const root = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses";
const g = (v: unknown) => (typeof v === "number" ? Number(v.toPrecision(4)) : v);
for (const slug of process.argv.slice(2)) {
  const asset = JSON.parse(readFileSync(`${root}/${slug}/🔣️.json`, "utf8")).asset;
  for (const pose of (asset.poses as { id: string }[]).map((p) => p.id)) {
    const r = solveStructure(evaluate(asset as never, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: 100 } } as never)) as Record<string, any>;
    const members = Object.values(r.members ?? {}) as { bone: string; deflection: { x: number; y: number }[] | null }[];
    const defl = members.filter((m) => m.deflection).map((m) => `${m.bone} tip ${g(m.deflection![m.deflection!.length - 1]!.y * 1000)} mm max ${g(Math.max(...m.deflection!.map((p) => Math.abs(p.y))) * 1000)} mm`);
    const joints = Object.values(r.joints ?? {}) as { bone: string; momentNm: number; shearN: number }[];
    const mom = joints.filter((j) => Math.abs(j.momentNm) > 1).map((j) => `${j.bone} M ${g(j.momentNm / 1e6)} MNm V ${g(j.shearN / 1e3)} kN`);
    const notes = ((r.notes ?? []) as { en?: string }[]).map((n) => n.en ?? "").filter((n) => /unbalanced|not solved/i.test(n)).map((n) => n.slice(0, 100));
    console.log(`${slug} ${pose} residual fx ${g(r.residual?.fxN)} fy ${g(r.residual?.fyN)} N mx ${g(r.residual?.mxNm)} mz ${g(r.residual?.mzNm)} Nm | reactions ${(r.reactions ?? []).map((x: any) => `${x.anchor} ${g(x.fyN / 1e3)} kN`).join(", ")} | ${mom.join("; ")} | ${defl.join("; ")} | flags ${notes.join(" / ") || "none"}`);
  }
}
