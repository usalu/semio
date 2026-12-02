/** 🎨️ The colours of the volleyball scene: how a staffage material becomes a painted surface. The realistic style of staffage carries the grey tone of every solid, but the colour of a material only by name (`pvc-court`, `jersey`, `cover-yellow`) and by its title ("court colour terracotta orange"); an asset that states a colour itself (a `colour`, `color`, `albedo` or `hex` field of its material, as the catalog grows them) wins over this table.
 *
 * Pure data and string rules: the scene applies the result to the materials of the merged library once, the team tint of the players stays a per-instance material copy.
 * @see ../🟦️.ts — where the palette meets the library
 * @see ../../🧍️figures/🟦️.ts — `FigureSurface`, the material behind every surface of a baked figure */

/** 🖌️ A painted material: sRGB `#rrggbb`, optionally the roughness, the metallic factor and the opacity of a translucent one. */
export interface Paint {
  readonly hex: string;
  readonly roughness?: number;
  readonly metallic?: number;
  readonly alpha?: number;
}

/** 🎽️ What a material is for the teams: the jersey takes the team colour, shorts a dark shade of it, everything else keeps its own colour. */
export type TeamRole = "jersey" | "shorts";

/** 📜️ One rule: the first whose pattern matches `id title` (lower case) paints the material; `hidden` marks what lies under the visible surface (it keeps its tone). */
interface Rule {
  readonly match: RegExp;
  readonly paint: Paint;
  readonly team?: TeamRole;
}

const RULES: readonly Rule[] = [
  { match: /^jersey\b|\bjersey$|trikot/, paint: { hex: "#e8e8e8", roughness: 0.9 }, team: "jersey" },
  { match: /nylon-clothing|shorts|board shorts|shorts-fabric|kurze hose/, paint: { hex: "#232a3a", roughness: 0.9 }, team: "shorts" },
  { match: /^skin\b|\bskin$|haut/, paint: { hex: "#d9a47c", roughness: 0.7 } },
  { match: /^hair\b|haar/, paint: { hex: "#43302a", roughness: 0.8 } },
  { match: /cotton-clothing|crew sock|sportsocke/, paint: { hex: "#f4f4f2", roughness: 0.95 } },
  { match: /leather-shoe|court shoe|hallenschuh/, paint: { hex: "#f0f0ee", roughness: 0.6 } },
  { match: /pad-foam|knee pad/, paint: { hex: "#2c3140", roughness: 0.9 } },
  { match: /visor-fabric|sun visor/, paint: { hex: "#f2f2f0", roughness: 0.9 } },
  { match: /^lens\b|sunglasses/, paint: { hex: "#14181f", roughness: 0.2, metallic: 0.2 } },
  { match: /terracotta|pvc-court/, paint: { hex: "#cf6a3a", roughness: 0.62 } },
  { match: /teal blue|free-zone|petrolblau/, paint: { hex: "#2c7a8c", roughness: 0.62 } },
  { match: /line-paint|line paint/, paint: { hex: "#f6f6f2", roughness: 0.6 } },
  { match: /brass/, paint: { hex: "#b58f4b", roughness: 0.4, metallic: 0.7 } },
  { match: /plywood/, paint: { hex: "#c8a26a", roughness: 0.8 } },
  { match: /pu-foam/, paint: { hex: "#6b7480", roughness: 0.9 } },
  { match: /sand-quartz|pale beige|quartz sand/, paint: { hex: "#e6d0a0", roughness: 0.97 } },
  { match: /tape-webbing|boundary tape|dark blue/, paint: { hex: "#1f3d78", roughness: 0.8 } },
  { match: /elastic-cord|shock cord/, paint: { hex: "#1d2430", roughness: 0.8 } },
  { match: /hdpe/, paint: { hex: "#4a5260", roughness: 0.7 } },
  { match: /cover-yellow|, yellow|gelb/, paint: { hex: "#f4c20d", roughness: 0.55 } },
  { match: /cover-blue|, blue|blau/, paint: { hex: "#1f56b8", roughness: 0.55 } },
  { match: /bladder/, paint: { hex: "#2a2a2e", roughness: 0.8 } },
  { match: /steel-coated|powder-coated/, paint: { hex: "#c3c8d0", roughness: 0.5, metallic: 0.4 } },
  { match: /steel-cable|wire rope/, paint: { hex: "#8e949c", roughness: 0.4, metallic: 0.7 } },
  { match: /padding-foam|blue pvc cover/, paint: { hex: "#1c4fa8", roughness: 0.85 } },
  { match: /canvas-polyester|white polyester/, paint: { hex: "#f3f3ef", roughness: 0.9 } },
  { match: /mesh-cord|knotless/, paint: { hex: "#16191f", roughness: 0.9, alpha: 0.6 } },
  { match: /grp-red|red stripes/, paint: { hex: "#d6382b", roughness: 0.5 } },
  { match: /grp-white|white stripes/, paint: { hex: "#f4f4f0", roughness: 0.5 } },
];

/** 🏷️ What a palette needs to know of an asset material. */
export interface MaterialSpec {
  readonly id: string;
  readonly title: { readonly en: string };
  readonly [field: string]: unknown;
}

const HEX = /^#[0-9a-f]{6}$/iu;
const FIELDS = ["colour", "color", "albedo", "baseColour", "baseColor", "hex"] as const;

/** 🖍️ The colour an asset material states itself (a `#rrggbb` in one of its colour fields), or `undefined`. */
export function statedColour(material: MaterialSpec): string | undefined {
  for (const field of FIELDS) {
    const value = material[field];
    if (typeof value === "string" && HEX.test(value)) return value.toLowerCase();
  }
  return undefined;
}

/** 🎨️ The paint of an asset material (stated colour first, then the table by id and title), or `undefined` for a material the table does not know (its tone stays). */
export function paintOf(material: MaterialSpec): Paint | undefined {
  const stated = statedColour(material);
  const key = `${material.id} ${material.title.en}`.toLowerCase();
  const rule = RULES.find((r) => r.match.test(key));
  if (stated) return { ...rule?.paint, hex: stated };
  return rule?.paint;
}

/** 🎽️ The team role of an asset material: `jersey`, `shorts` or `undefined`. */
export function teamRoleOf(material: MaterialSpec): TeamRole | undefined {
  const key = `${material.id} ${material.title.en}`.toLowerCase();
  return RULES.find((r) => r.match.test(key))?.team;
}

/** 🔦️ The home and away colours of the teams (sRGB). */
export const TEAM_COLOURS = { home: "#1d5fd1", away: "#d9480f" } as const;

/** 🧮️ `hex` scaled by `k` (a darker shade for shorts). */
export const shade = (hex: string, k: number): string => {
  const v = parseInt(hex.slice(1), 16), c = (s: number): string => Math.round(Math.min(255, ((v >> s) & 255) * k)).toString(16).padStart(2, "0");
  return `#${c(16)}${c(8)}${c(0)}`;
};
