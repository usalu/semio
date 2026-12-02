/** 📐️ The scale-aware bench of the futuristic atelier: the 1:50 drawing board and modelling bench of the approval set, writing `representations[scale]` and `volumes[scale]` of a rendition file and nothing else.
 * Run one asset: `repo capacity run --memory=1500 --cpu=1 -- <bun> ./🧰️atelier.ts <slug> [scale…]`; check: `… ./🧰️check.ts [slug…]`; look: `sh ./🧰️look.sh <slug> <scale>`.
 * @see ../🎚️futuristic-scale-rules.md
 * @see ../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/🧰️futuristic-atelier/🧰️board.ts
 */
import fs from "node:fs";
import path from "node:path";
import { CATALOG, Drawing as Drawing50 } from "../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/🧰️futuristic-atelier/🧰️board.ts";
import { Model as Model50 } from "../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/🧰️futuristic-volumes-atelier/🧰️board.ts";

export { both, box, flip, mirror, octagon, sides } from "../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/🧰️futuristic-atelier/🧰️board.ts";
export type { V } from "../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/🧰️futuristic-atelier/🧰️board.ts";
export type { P } from "../../../☀️29/STAFFAGE-STYLES-REALISTIC-GOOFY-AQUARELL-MANGA-FUTURISTIC-RETRO/🧰️futuristic-volumes-atelier/🧰️board.ts";
export type Scale = 50 | 100 | 200 | 500;
type Text = { readonly en: string; readonly de: string };
export type Decisions = Record<"essence" | "proportions" | "simplified" | "omitted", Text>;
const SCALES = ["50", "100", "200", "500"] as const;

const line = (value: unknown) => JSON.stringify(value);
const rows = (list: readonly unknown[], indent: string) => "[\n" + list.map((s) => indent + line(s)).join(",\n") + "\n" + indent.slice(2) + "]";
const decided = (d: Decisions, indent: string) => `{\n${(["essence", "proportions", "simplified", "omitted"] as const).map((k) => `${indent}  "${k}": ${line(d[k])}`).join(",\n")}\n${indent}}`;

/** 💾️ The rendition document in the layout of the approval set: one shape and one solid per line. */
function layout(document: any): string {
  const r = document.rendition;
  const keys = (o: Record<string, unknown>) => SCALES.filter((s) => o[s] !== undefined);
  const representation = (v: any) => `{
        "status": "authored",
        "denominator": ${v.denominator},
        "validRange": ${line(v.validRange)},
        "geometry": {
          "elevation": ${rows(v.geometry.elevation, "            ")},
          "front": ${rows(v.geometry.front, "            ")},
          "plan": ${rows(v.geometry.plan, "            ")}
        },
        "decisions": ${decided(v.decisions, "        ")}
      }`;
  const volume = (v: any) => `{
        "status": "authored",
        "denominator": ${v.denominator},${v.outlineMm === undefined ? "" : `\n        "outlineMm": ${v.outlineMm},`}
        "body": ${rows(v.body, "          ")},
        "decisions": ${decided(v.decisions, "        ")}
      }`;
  return `{
  "$schema": ${line(document.$schema)},
  "version": ${line(document.version)},
  "rendition": {
    "asset": ${line(r.asset)},
    "style": "futuristic",
    "provenance": ${line(r.provenance)},
    "representations": {
${keys(r.representations).map((s) => `      "${s}": ${representation(r.representations[s])}`).join(",\n")}
    },
    "volumes": {
${keys(r.volumes).map((s) => `      "${s}": ${volume(r.volumes[s])}`).join(",\n")}
    }
  }
}
`;
}

/** ✍️ Puts one scale of one part (`representations` or `volumes`) into the rendition file of an asset; the file is re-read right before it is written and every other scale keeps its content. */
function put(folder: string, asset: any, part: "representations" | "volumes", scale: Scale, value: unknown, notes: Text | null): void {
  const file = path.join(CATALOG, folder, "🎭️styles", "futuristic", "🔣️.json");
  const document = fs.existsSync(file)
    ? JSON.parse(fs.readFileSync(file, "utf8"))
    : { $schema: "../../../../../🧬️schema/🎭️style/🔣️.json", version: "semio.staffage-style/v1", rendition: { asset: asset.id, style: "futuristic", provenance: { author: "semio staffage atelier (futuristic)", method: "handcrafted", created: "2026-11-30", notes }, representations: {}, volumes: {} } };
  if (!fs.existsSync(file) && notes === null) throw new Error(`${folder}: a new rendition needs provenance notes`);
  const before = JSON.stringify(document.rendition);
  document.rendition[part][String(scale)] = value;
  const text = layout(document);
  const check = JSON.parse(text);
  for (const p of ["representations", "volumes"] as const) for (const s of SCALES) if (!(p === part && s === String(scale)) && JSON.stringify(check.rendition[p][s]) !== JSON.stringify(JSON.parse(before)[p][s])) throw new Error(`${file}: ${p}.${s} would change`);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text);
}

/** 🎨️ One drawing in three views at one scale. */
export class Drawing extends Drawing50 {
  constructor(folder: string, readonly scale: Scale, pens: { readonly body: number; readonly detail: number } | null = null, private readonly notes: Text | null = null) {
    super(folder, pens);
  }

  /** 💾️ Writes `representations[scale]` with the valid range of the realistic representation of that scale. */
  override write(decisions: Decisions): void {
    const real = this.asset.representations[String(this.scale)];
    if (real?.status !== "authored") throw new Error(`${this.folder}: no authored realistic representation at 1:${this.scale}`);
    put(this.folder, this.asset, "representations", this.scale, { status: "authored", denominator: this.scale, validRange: real.validRange, geometry: this.geometry, decisions }, this.notes);
    console.log("drew", this.folder, `1:${this.scale}`, Object.entries(this.geometry).map(([view, list]) => `${view} ${list.length}`).join(" · "));
  }
}

/** 🗿️ One handcrafted body at one scale. */
export class Model extends Model50 {
  constructor(folder: string, readonly scale: Scale, materials: Readonly<Record<string, string>>) {
    super(folder, materials);
  }

  /** 💾️ Writes `volumes[scale]`. */
  override write(decisions: Decisions): void {
    put(this.folder, this.asset, "volumes", this.scale, { status: "authored", denominator: this.scale, ...(this.asset.category === "humans" && this.scale === 500 ? { outlineMm: 0.04 } : {}), body: this.body, decisions }, null);
    console.log("modelled", this.folder, `1:${this.scale}`, this.body.length, "solids");
  }
}
