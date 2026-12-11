/** 🧰️ The live texts of caption fit: the scene texts, the explanation box lines and the sheet caption lines the owned code produces, so the fixture can be dumped and the subject can prove it is current.
 *
 * @see ./🥒️.feature — the scenarios
 */
import { PLANAR_VIEWPOINTS, type Asset, type Language } from "../../../🧬️schema/🟦️.ts";
import { defaultDepictionOptions, depict } from "../../../🔨️modules/🎨️depiction/🟦️.ts";
import { explanationBox } from "../../../🔨️modules/🎨️depiction/🪧️explanation/🟦️.ts";
import { captionLines } from "../../../🔨️modules/🎨️depiction/🖨️preview/🟦️.ts";
import { evaluate } from "../../../🔨️modules/🧮️evaluation/🟦️.ts";
import { RepresentationError } from "../../../🔨️modules/🖨️representation/🟦️.ts";
import { ANNOTATION_TEXT_MM, LABEL_TEXT_MM } from "../../../🔨️modules/📐️units/🟦️.ts";
import { catalogAssetsById } from "../../🧰️support/🧊️.ts";

export type Text = { text: string; size: number; bold: boolean };
export type SceneEntry = { name: string; width: number; x: number; anchor: string; text: Text };
export type BoxEntry = { name: string; width: number; text: Text };
export type CaptionRow = { cell: number; lines: string[] };
export type LiveTexts = { drawn: number; scene: SceneEntry[]; boxes: BoxEntry[]; caption: string; captions: CaptionRow[] };

export const SCENES: readonly (readonly [string, number])[] = [["gas-boiler", 200], ["gas-hob", 200], ["gas-hob", 100], ["ceiling-diffuser", 50]];
export const CAPTION = "light-and-burn@150 · Section A-A through the middle seat and the back cushion";
export const CELLS = [20, 35, 60];
const REASON = { en: "The 0.15 mm gaps between the 2000 mm slats 100 mm apart are 0.003 mm on paper and close at every printable pen 0000 1111 8888 2000 2000 2000 2000 2000 2000 2000 2000 2000 2000", de: "Die Lücken von 0,15 mm zwischen den 2000 mm langen Latten im Abstand von 100 mm messen 0,003 mm auf dem Papier und schließen sich bei jeder druckbaren Feder 0000 1111 8888 2000 2000 2000 2000 2000 2000 2000 2000 2000 2000" };

export async function liveTexts(): Promise<LiveTexts> {
  const assets = await catalogAssetsById(["gas-boiler", "gas-hob", "ceiling-diffuser"]);
  let drawn = 0;
  const scene: SceneEntry[] = [];
  for (const [id, denominator] of SCENES)
    for (const viewpoint of PLANAR_VIEWPOINTS)
      for (const language of ["en", "de"] as Language[]) {
        const asset = assets.get(id)!;
        const selector = { kind: "scale", scale: { denominator } } as const;
        const state = evaluate(asset, { kind: "pose", pose: asset.presentation.defaultPose }, selector);
        let built;
        try {
          built = depict(state, { ...defaultDepictionOptions("realistic", "dark-line", language, denominator, viewpoint), representation: selector });
        } catch (error) {
          if (error instanceof RepresentationError) continue;
          throw error;
        }
        drawn++;
        for (const layer of built.layers) for (const item of layer.items) if (item.kind === "text") scene.push({ name: `${id} 1:${denominator} ${viewpoint} ${language} "${item.text}"`, width: built.widthMm, x: item.x, anchor: item.anchor, text: { text: item.text, size: item.sizeMm, bold: item.weight === "bold" } });
      }
  const asset: Asset = [...assets.values()][0]!;
  const resolution = { kind: "unavailable", requested: 2000, cause: "outside-valid-range", reason: REASON, limitingFeature: { en: "slat 2000 x 8 mm", de: "Latte 2000 x 8 mm" }, limitingSizeM: 0.008, supported: [50, 100, 200], alternatives: [{ kind: "scale", denominator: 200 }] } as const;
  const boxes: BoxEntry[] = [];
  for (const language of ["en", "de"] as Language[])
    for (const width of [50, 60, 80])
      for (const line of explanationBox(asset, resolution, language, width).lines) boxes.push({ name: `${language} ${width} mm "${line.text}"`, width, text: { text: line.text, size: line.bold ? ANNOTATION_TEXT_MM : LABEL_TEXT_MM, bold: line.bold } });
  return { drawn, scene, boxes, caption: CAPTION, captions: CELLS.map((cell) => ({ cell, lines: captionLines(CAPTION, cell) })) };
}
