/** [DEBUG] Old (quadratic) against new compactData: identical bytes on real drawings and random paths. Usage: bun compact.ts <style> <dir> <id> <den> <viewpoint> */
import { readFileSync } from "node:fs";
const CAT = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog";
const SRC = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules";
const num = (v: number): string => { const t = (Math.round(v * 10000) / 10000).toString(); return t === "-0" ? "0" : t; };
const short = (v: number): string => num(v).replace(/^(-?)0\./u, "$1.");
const oldData = (commands: any[]): string => {
  let text = ""; let previous = "";
  for (const c of commands) {
    if (c.op === "Z") { text += "Z"; previous = "Z"; continue; }
    text += c.op === previous && c.op !== "M" ? "" : c.op;
    previous = c.op;
    const values = c.op === "C" ? [c.x1, c.y1, c.x2, c.y2, c.x, c.y] : [c.x, c.y];
    for (const value of values.map(short)) text += (/[\d.]$/u.test(text) && !value.startsWith("-") ? " " : "") + value;
  }
  return text;
};
const { compactData } = await import(`${SRC}/📤️export/🖼️svg/🟦️.ts`);
if (typeof compactData !== "function") throw new Error("compactData is not exported");
let paths = 0, bytes = 0, bad = 0;
const check = (commands: any[]): void => { paths++; const a = oldData(commands), b = compactData(commands); bytes += a.length; if (a !== b) { bad++; if (bad < 4) console.log("DIFF", a.slice(0, 120), "|", b.slice(0, 120)); } };
let seed = 7; const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff;
for (let n = 0; n < 3000; n++) {
  const cmds: any[] = []; const len = 1 + Math.floor(rnd() * 40);
  for (let i = 0; i < len; i++) { const r = rnd(); const v = () => (rnd() - 0.5) * (rnd() < 0.3 ? 2 : 400);
    cmds.push(r < 0.15 ? { op: "M", x: v(), y: v() } : r < 0.6 ? { op: "L", x: v(), y: v() } : r < 0.8 ? { op: "C", x1: v(), y1: v(), x2: v(), y2: v(), x: v(), y: v() } : { op: "Z" }); }
  check(cmds);
}
const [style, dir, id, den, viewpoint] = process.argv.slice(2) as [string, string, string, string, string];
if (id) {
  const { evaluate } = await import(`${SRC}/🧮️evaluation/🟦️.ts`);
  const { depict, defaultDepictionOptions } = await import(`${SRC}/🎨️depiction/🟦️.ts`);
  const asset = JSON.parse(readFileSync(`${CAT}/${dir}/${id}/🔣️.json`, "utf8")).asset;
  const rendition = JSON.parse(readFileSync(`${CAT}/${dir}/${id}/🎭️styles/${style}/🔣️.json`, "utf8")).rendition;
  const st = JSON.parse(readFileSync(`${CAT}/🎭️styles/${style}/🔣️.json`, "utf8")).style;
  const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, { kind: "scale", scale: { denominator: Number(den) } }, { style: st, rendition });
  const scene = depict(state, defaultDepictionOptions(style, "light-solid", "en", Number(den), viewpoint));
  for (const l of scene.layers) for (const i of l.items) if (i.kind === "path") check(i.commands as any[]);
}
console.log(JSON.stringify({ style, id, paths, bytes, bad }));
