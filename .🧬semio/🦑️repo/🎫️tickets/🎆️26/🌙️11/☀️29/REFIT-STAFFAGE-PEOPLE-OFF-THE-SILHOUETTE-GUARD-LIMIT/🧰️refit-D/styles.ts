/** 🎭️ A diagnosis, never a write: `bun styles.ts <id|file.json> <samples> <clip>…` evaluates every style rendition of the asset folder (the asset itself may be a trial copy; the renditions are those of the catalog) in the named clips at evenly spaced times and every authored scale, draws the three views in line mode through `resolveViews` with the rendition as `styling`, and prints per style the issues of `validateRendition`, the drawings made, and every error, unavailable view, empty or non-finite scene. Run it through `run.sh` of lane A.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts — `validateRendition` */
import { readDoc } from "../../../☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️matrix/MR/lib.ts";
import { availableStyles, loadStyles, readRendition } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/📥️files/🟦️.ts";
import { validateRendition } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🎭️styles/🟦️.ts";
import { defaultDepictionOptions } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🟦️.ts";
import { resolveViews } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🔭️multiview/🟦️.ts";
import { PLANAR_VIEWPOINTS } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";

const [name, count, ...clips] = process.argv.slice(2) as string[];
const asset = readDoc(name!).doc.asset;
const folder = "👤️humans";
const samples = Number(count);
const finite = (value: unknown): boolean => (typeof value === "number" ? Number.isFinite(value) : value === null || typeof value !== "object" ? true : Object.values(value as object).every(finite));
const styles = await loadStyles();
for (const id of (await availableStyles(folder, asset.id)).filter((style) => style !== "realistic")) {
  const style = styles.find((loaded) => loaded.style.id === id)!.style;
  const rendition = (await readRendition(folder, asset.id, id))!.rendition;
  const issues = validateRendition(asset, style, rendition);
  const problems: string[] = [];
  let drawn = 0;
  for (const clip of clips) {
    const duration = asset.clips.find((c: any) => c.id === clip).durationS as number;
    for (const denominator of [50, 100, 200, 500].filter((d) => asset.representations[String(d)]?.status === "authored"))
      for (let i = 0; i < samples; i++) {
        const timeS = (duration * i) / Math.max(1, samples - 1);
        const at = `${clip}@${timeS.toFixed(3)} 1:${denominator}`;
        try {
          const multi = resolveViews(asset, { kind: "clip", clip, timeS } as any, { kind: "scale", denominator } as any, "dark-line", { ...defaultDepictionOptions(id as any, "dark-line", "en", denominator as any), styling: { style, rendition } } as any) as any;
          for (const view of PLANAR_VIEWPOINTS) {
            const drawing = multi.views[view];
            if (drawing.kind !== "drawing") problems.push(`${at} ${view}: unavailable ${drawing.code}`);
            else if (drawing.scene.layers.every((layer: any) => layer.items.length === 0)) problems.push(`${at} ${view}: empty scene`);
            else if (!finite(drawing.scene.layers)) problems.push(`${at} ${view}: non-finite scene`);
            else drawn++;
          }
        } catch (error) {
          problems.push(`${at}: ${(error as Error).message}`);
        }
      }
  }
  console.log(`${asset.id} ${id}: ${issues.length} rendition issues, ${drawn} drawings, ${problems.length} problems${problems.slice(0, 4).map((p) => `\n  ${p}`).join("")}${issues.slice(0, 3).map((i: any) => `\n  ${i.code} ${i.path}`).join("")}`);
}
