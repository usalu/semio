/** 🔗️ Enlarges the ends and bends of the pipes of a house in its 1:50 model: `bun joints.ts <house.json> <spots.json> <out.png> [columns]`, a spot being {title, at: [x, y, z], turn, tilt, size} in metres and degrees.
 * `T` names the folder of the render tools (r3-sheet.ts, r3-lib.ts). */
import { readFileSync } from "node:fs";
import { basename, dirname } from "node:path";
const T = process.env.T!;
const { Canvas } = await import(`${T}/volumes-raster.ts`);
const { bodyItems } = await import(`${T}/volumes-render.ts`);
const { loadAsset } = await import(`${T}/volumes-lib.ts`);
const { Panel, cameraAt, listsIn, queryOf, rigAt, savePng } = await import(`${T}/r3-lib.ts`);

type Spot = { title: string; at: number[]; turn: number; tilt: number; size: number };
const [file, list, out, columns = "4"] = process.argv.slice(2);
const slug = basename(dirname(file!));
const spots = (JSON.parse(readFileSync(list!, "utf8")) as Record<string, Spot[]>)[slug]!;
const asset = loadAsset(file!);
const lists = listsIn(asset, 50, rigAt(asset, 50, queryOf(asset, undefined, undefined, undefined)).frames);
const paint = new Map((asset.materials as { id: string; colour?: string; opacity?: number }[]).map((m) => [m.id, m]));
const items = bodyItems(asset, lists, 50).map(({ mesh, color }: { mesh: unknown; color: number[] }, i: number) => {
  const m = paint.get(lists.solids.body[i]!.material);
  return { mesh, color: m?.colour ? [1, 3, 5].map((k) => parseInt(m.colour!.slice(k, k + 2), 16)) : color, key: lists.solids.body[i]!.material, opacity: m?.opacity ?? 1 };
});
const [side, wide] = [560, Number(columns)];
const sheet = new Canvas(wide * side, Math.ceil(spots.length / wide) * side, [255, 255, 255]);
spots.forEach((spot, n) => {
  const cam = cameraAt(spot.turn, spot.tilt);
  const on = (axis: number[]) => axis.reduce((sum, v, k) => sum + v * spot.at[k]!, 0);
  const place = { cam, scale: (side - 8) / spot.size, cx: on(cam.r), cy: on(cam.u), ox: side / 2, oy: side / 2 };
  const panel = new Panel(side - 4, side - 4, [247, 247, 244], 2);
  panel.draw(place, items.filter((i: { opacity: number }) => i.opacity >= 1));
  panel.shade(place);
  panel.glaze(place, items.filter((i: { opacity: number }) => i.opacity < 1), Infinity);
  const c = panel.canvas();
  c.text(8, 8, spot.title, [20, 20, 20], 1);
  sheet.blit(c, (n % wide) * side, Math.floor(n / wide) * side);
});
savePng(out!, sheet);
console.log(slug, spots.length, "spots");
