/** 🖼️ Verification sheets of the beach volleyball player: side elevation, front elevation and plan of poses and clip instants, drawn from the
 * evaluated shapes of one scale with the sand line, the ball contact anchors (red) and the active contacts (blue), as SVG and PNG.
 * repo tools exec bun -- render.ts <asset.json> <out-name> <scale> <spec...>   spec: a pose id, or clip@seconds, or clip@a..b/n (n instants), or clip@all
 * The environment variables SHEET_VIEWS (default elevation,front,plan) and SHEET_COLS (default 3) choose the views and the columns of the sheet. */
import { join, resolve } from "node:path";
import { mkdirSync } from "node:fs";
import sharp from "../../../../../../../../../node_modules/sharp/lib/index.js";
import { evaluate } from "../../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";

const [file, name, scale, ...specs] = process.argv.slice(2);
const OUT = join(resolve(import.meta.dir, "../.."), "🗑️generated/beach-volleyball-player");
mkdirSync(OUT, { recursive: true });
const a = (await Bun.file(file!).json()).asset;
type Q = { label: string; query: any };
const queries: Q[] = specs.flatMap((spec): Q[] => {
  const [id, time] = spec.split("@");
  if (time === undefined) return [{ label: id!, query: { kind: "pose", pose: id } }];
  const range = /^([\d.]+)\.\.([\d.]+)\/(\d+)$/.exec(time);
  const clip = a.clips.find((c: any) => c.id === id);
  const times = time === "all" ? Array.from({ length: 9 }, (_, i) => (clip.durationS * i) / 8) : range ? Array.from({ length: Number(range[3]) }, (_, i) => Number(range[1]) + ((Number(range[2]) - Number(range[1])) * i) / (Number(range[3]) - 1)) : [Number(time)];
  return times.map((t) => ({ label: `${id} @ ${t.toFixed(3)} s`, query: { kind: "clip", clip: id, timeS: t } }));
});
const K = 150, W = 3.1 * K, H = 3.0 * K;
const WANTED = (process.env.SHEET_VIEWS ?? "elevation,front,plan").split(","), COLS = Number(process.env.SHEET_COLS ?? 3);
let cell = 0;
const cells: string[] = [];
queries.forEach((q) => {
  const st: any = evaluate(a, q.query, { kind: "scale", scale: { denominator: Number(scale) } } as any);
  const cx = st.bones["pelvis"].frame.o.x, cz = st.bones["pelvis"].frame.o.z;
  const views: [string, (p: { x: number; y: number }) => [number, number], (x: number, y: number, z: number) => [number, number]][] = [
    ["elevation", (p) => [(p.x - cx + 1.3) * K, (2.85 - p.y) * K], (x, y) => [(x - cx + 1.3) * K, (2.85 - y) * K]],
    ["front", (p) => [(p.x - cz + 1.55) * K, (2.85 - p.y) * K], (_x, y, z) => [(z - cz + 1.55) * K, (2.85 - y) * K]],
    ["plan", (p) => [(p.x - cx + 1.3) * K, (1.5 - (p.y - cz)) * K], (x, _y, z) => [(x - cx + 1.3) * K, (1.5 - (z - cz)) * K]],
  ];
  views.filter(([view]) => WANTED.includes(view)).forEach(([view, P, A]) => {
    const col = cell % COLS, row = Math.floor(cell / COLS);
    cell++;
    const shapes = [...st.shapes[view]].sort((s: any, t: any) => s.shape.z - t.shape.z);
    const body = shapes.map((e: any) => {
      const g = Math.round(40 + e.shape.tone * 200);
      const d = e.rings.map((ring: any) => "M" + ring.map((p: any) => P(p).map((v) => v.toFixed(1)).join(",")).join("L") + (e.closed ? "Z" : "")).join("");
      return `<path d="${d}" fill="${e.shape.filled && e.closed ? `rgb(${g},${g},${g})` : "none"}" fill-rule="evenodd" stroke="#111" stroke-width="0.6"/>`;
    }).join("");
    const dots = Object.values(st.anchors).filter((x: any) => x.anchor.kind === "attachment" || st.contacts.includes(x.anchor.id)).map((x: any) => { const [px, py] = A(x.at.x, x.at.y, x.z); return `<circle cx="${px.toFixed(1)}" cy="${py.toFixed(1)}" r="2.6" fill="${x.anchor.kind === "attachment" ? "#e00" : "#06f"}"/>`; }).join("");
    const ground = view === "plan" ? "" : `<line x1="0" y1="${2.85 * K}" x2="${W}" y2="${2.85 * K}" stroke="#c90" stroke-width="1"/><line x1="0" y1="${(2.85 - 2.43) * K}" x2="${W}" y2="${(2.85 - 2.43) * K}" stroke="#9cf" stroke-width="0.6" stroke-dasharray="4 3"/>`;
    cells.push(`<g transform="translate(${col * W},${row * H})"><rect width="${W}" height="${H}" fill="white" stroke="#ccc"/>${ground}${body}${dots}<text x="6" y="14" font-family="Helvetica" font-size="12">${q.label} · ${view} · hip x ${cx.toFixed(2)}</text></g>`);
  });
});
const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${COLS * W}" height="${Math.ceil(cell / COLS) * H}">${cells.join("")}</svg>`;
await Bun.write(join(OUT, `${name}.svg`), svg);
await sharp(Buffer.from(svg)).flatten({ background: "#ffffff" }).png().toFile(join(OUT, `${name}.png`));
console.log(join(OUT, `${name}.png`));
