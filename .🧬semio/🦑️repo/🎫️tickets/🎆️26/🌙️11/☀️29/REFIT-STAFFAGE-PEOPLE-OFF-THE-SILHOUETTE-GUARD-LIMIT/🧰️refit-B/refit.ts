/** 🪡️ The refit of one person from its recipe: refit.ts <id> --out <file> reads `people/<id>.json` and redraws the named shapes from the body, in this order per scale: `renames` (view → [old id, new id]: a shape that takes the id of the solid it becomes), `removes` (view → shape ids, the pieces an earlier round stacked beside a shape), `lofts` (shapes drawn as the loft of the body solid of their id, in every view that draws them), `loftAs` ([shape, solid] where the ids differ), `adds` ([solid, like]: a loft of the body that no shape drew, added under the shape `like` in every view that draws `like`), `tubes` (straight slender boxes as lofts), `bodies` ([shape, solid, like?, "over"?]: the shape drawn as that body solid; the entries of one shape, and the entries laid under it whose solid is of the same bone, become one `body` shape that names them all, so a hand with its fingers stays one outline; a solid of another bone becomes a shape of its own under `like`, or over it), `capsules` ([shape, solid, like?]: a round capsule as a loft), `boxes` (boxes square to their bone as the prism of their rectangle), `shapes` (view → whole shapes that replace the shape of their id, written by `baffles.py`), `outlines` (view → specs of `R2-HB/outline.ts`, applied from `people/<id>.ops.json` that `outline.sh` wrote), `sets` ([view, shape, fields]: single fields set by hand) and `notes` (decision key → sentence in en and de, appended once). Idempotent.
 * @see ./kit.ts — the operations */
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { VIEWS, open, type View } from "./kit.ts";

const id = process.argv[2]!;
process.argv.splice(2, 1);
const recipe = JSON.parse(readFileSync(join(import.meta.dir, "people", `${id}.json`), "utf8"));
const p = open(id);
const scales = (key: string): [number, any][] => Object.entries(recipe[key] ?? {}).map(([scale, value]) => [Number(scale), value]);
for (const [scale, byView] of scales("renames")) for (const [view, pairs] of Object.entries(byView as Record<string, [string, string][]>)) for (const [from, to] of pairs) { const shape = p.shapes(scale, view as View).find((s) => s.id === from); if (shape !== undefined) shape.id = to; }
for (const [scale, byView] of scales("removes")) for (const [view, names] of Object.entries(byView as Record<string, string[]>)) p.remove(scale, view as View, ...names);
for (const [scale, names] of scales("lofts")) for (const name of names as string[]) p.loft(scale, p.viewsOf(scale, name), name);
for (const [scale, pairs] of scales("loftAs")) for (const [name, from] of pairs as [string, string][]) p.loft(scale, p.viewsOf(scale, name), name, from);
for (const [scale, pairs] of scales("adds")) for (const [name, like, set] of pairs as [string, string, Record<string, unknown>?][]) p.loft(scale, VIEWS.filter((view) => p.viewsOf(scale, like).includes(view) || p.viewsOf(scale, name).includes(view)), name, name, { like, set });
for (const [scale, names] of scales("tubes")) for (const name of names as string[]) p.tube(scale, p.viewsOf(scale, name), name);
for (const [scale, list] of scales("bodies")) {
  const groups = new Map<string, { of: string[]; bone: string; like?: string; over: boolean }>();
  for (const [name, from, like, over] of list as [string, string, string?, string?][]) {
    const bone = p.solid(scale, from).bone as string;
    const host = like !== undefined && groups.get(like)?.bone === bone ? like : groups.get(name)?.bone === bone || !groups.has(name) ? name : from;
    const group = groups.get(host) ?? { of: [], bone, like: host === like ? undefined : like, over: over === "over" };
    if (!group.of.includes(from)) group.of.push(from);
    groups.set(host, group);
  }
  for (const [name, group] of groups) { try { p.bodyOf(scale, name, group.of, group.like, group.over); } catch (error) { console.log(`by hand: ${(error as Error).message}`); } }
}
for (const [scale, list] of scales("capsules")) for (const [name, from, like] of list as [string, string, string?][]) p.capsule(scale, VIEWS.filter((view) => p.viewsOf(scale, name).includes(view) || (like !== undefined && p.viewsOf(scale, like).includes(view))), name, from, like);
for (const [scale, names] of scales("boxes")) for (const name of names as string[]) p.box(scale, p.viewsOf(scale, name), name);
for (const [scale, byView] of scales("shapes")) for (const [view, list] of Object.entries(byView as Record<string, any[]>)) for (const shape of list) { const all = p.shapes(scale, view as View); all[all.findIndex((s) => s.id === shape.id)] = shape; }
if (Object.values(recipe.outlines ?? {}).some((byView: any) => Object.values(byView).some((specs: any) => specs.length > 0))) p.outlines();
for (const [scale, list] of scales("sets")) for (const [view, name, fields] of list as [View, string, Record<string, unknown>][]) p.set(scale, view, name, fields);
for (const [scale, byKey] of scales("notes")) for (const [key, text] of Object.entries(byKey as Record<string, { en: string; de: string }>)) p.note(scale, key, text.en, text.de);
p.done();
