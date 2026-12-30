/** 🧺️ Shared helpers of the turned paint order checks: the catalogue, its styles and the items one view sorts, as `prepare` collects them. */
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

export const S = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
export const load = (path: string): Promise<any> => import(pathToFileURL(join(S, "🔨️modules", path)).href);
export const files = await load("🗂️catalog/📥️files/🟦️.ts");
export const { evaluate } = await load("🧮️evaluation/🟦️.ts");
export const { penOfShape, sourceOf } = await load("🎨️depiction/🧩️shapes/🟦️.ts");
export const styles = new Map<string, any>((await files.loadStyles()).map((entry: any) => [entry.style.id, entry.style]));
export const VIEWS = ["elevation", "front", "plan"] as const;

/** 🎭️ The drawings of one asset: the realistic one and every rendition on disk. */
export async function drawings(loaded: any): Promise<{ readonly id: string; readonly styling: any }[]> {
  const list: { id: string; styling: any }[] = [{ id: "realistic", styling: undefined }];
  for (const id of await files.availableStyles(loaded.categoryFolder, loaded.asset.id)) {
    if (id === "realistic") continue;
    const document = await files.readRendition(loaded.categoryFolder, loaded.asset.id, id);
    if (document !== null) list.push({ id, styling: { style: styles.get(id), rendition: document.rendition } });
  }
  return list;
}

/** 🔭️ The items of one view in authored paint order, as `prepare` hands them to the depth order. */
export function itemsOf(state: any, view: (typeof VIEWS)[number]): any[] {
  const source = sourceOf(state);
  if (source.paperUnits) return [];
  return state.shapes[view]
    .map((e: any, index: number) => ({ e, index }))
    .filter(({ e }: any) => (e.shape.mask === true || penOfShape(source.pens, e.shape) !== null) && e.rings.some((ring: any[]) => ring.length > 1))
    .sort((a: any, b: any) => a.e.shape.z - b.e.shape.z || a.index - b.index)
    .map(({ e }: any) => e);
}
