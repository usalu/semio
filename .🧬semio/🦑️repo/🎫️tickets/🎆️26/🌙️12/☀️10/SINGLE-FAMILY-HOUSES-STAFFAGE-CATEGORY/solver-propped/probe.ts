/** 🔬️ Prints reactions, residual and the flagged notes of chosen catalog poses: `probe.ts <asset/pose> …`. */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { solveStructure } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🏗️structure/🟦️.ts";

const root = join(import.meta.dir, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const files: string[] = [];
const walk = (dir: string): void => {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path);
    else if (name === "🔣️.json") files.push(path);
  }
};
walk(root);
const r = (x: number): number => Math.round(x * 100) / 100;
for (const target of process.argv.slice(2)) {
  const [id, pose] = target.split("/");
  const file = files.find((f) => f.includes(`/${id}/`))!;
  const asset = JSON.parse(readFileSync(file, "utf8")).asset;
  const scale = process.env["DENOM"] ?? "100";
  const result = solveStructure(evaluate(asset, { kind: "pose", pose } as never, { kind: "scale", scale: { denominator: Number(scale) } } as never));
  console.log("==", target, "residual", Object.entries(result.residual).map(([k, v]) => `${k}=${r(v as number)}`).join(" "));
  console.log(" supports", result.reactions.map((x) => `${x.anchor}:${r(x.fxN)},${r(x.fyN)},${r(x.fzN)}|${r(x.mxNm)},${r(x.myNm)},${r(x.mzNm)}${x.active ? "" : " off"}`).join("  "));
  console.log(" notes", result.notes.map((n) => n.en).filter((n) => /not solved|Unbalanced|Collinear|did not converge|Unsupported|indeterminate/.test(n)).map((n) => n.slice(0, 260)));
  console.log(" loads", result.applied.map((a) => `${a.id}@${a.bone}:${r(a.fxN)},${r(a.fyN)},${r(a.fzN)}`).join(" "));
}
