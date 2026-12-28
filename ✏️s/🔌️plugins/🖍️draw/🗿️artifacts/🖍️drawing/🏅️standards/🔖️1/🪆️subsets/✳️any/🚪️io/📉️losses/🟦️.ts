/** 📉️ What a finished export could not carry over that the person may not expect, counted per language-neutral code and said in English and German; the TypeScript twin of 🦀️.rs. */
import type { Notice, NoticeText } from "../../../../../../../../../../../🧰️framework/🔨️modules/⚠️diagnostic/📣️notice/🟦️";
import rule from "./🧾️rule/🔣️.json";

/** 🗣️ One code with its words for one and for several. */
export type NoticeWords = { code: string; en: readonly [string, string]; de: readonly [string, string] };
/** 🧬️ What one exported layer is, as far as losses care. */
export type LayerFacts = { visible: boolean; image: boolean; gradientOrPatternFill: boolean; stroked: boolean };
/** 🎬️ What a resolved scene node shows, as far as writers simplify it. */
export type NodeFacts = { text: boolean; image: boolean; conic: number; patterns: number; blurStarts: boolean; faded: boolean; blended: boolean; softened: boolean; recoloured: boolean };
/** 🗂️ One layer of a drawing document, as far as losses read it. */
export type LossLayer = { kind: string; id: string; visible: boolean; attributes: { fill: { kind: string } | null; stroke: object | null }; children?: readonly LossLayer[] };
/** 🔢️ Counts by code. */
export type Counts = Record<string, number>;

/** 🧾️ Every code an export reports, in the order they are said. */
export const EXPORT_NOTICES: readonly NoticeWords[] = [
  { code: "draw.export.hiddenLayer", en: ["{count} hidden layer", "{count} hidden layers"], de: ["{count} ausgeblendete Ebene", "{count} ausgeblendete Ebenen"] },
  { code: "draw.export.image", en: ["{count} image", "{count} images"], de: ["{count} Bild", "{count} Bilder"] },
  { code: "draw.export.gradientOrPatternFill", en: ["{count} gradient or pattern fill", "{count} gradient or pattern fills"], de: ["{count} Verlaufs- oder Musterfüllung", "{count} Verlaufs- oder Musterfüllungen"] },
  { code: "draw.export.strokeDetail", en: ["{count} outline style", "{count} outline styles"], de: ["{count} Konturstil", "{count} Konturstile"] },
  { code: "draw.export.opacity", en: ["opacity of {count} part", "opacity of {count} parts"], de: ["Deckkraft von {count} Teil", "Deckkraft von {count} Teilen"] },
  { code: "draw.export.blendMode", en: ["blend mode of {count} part", "blend mode of {count} parts"], de: ["Mischmodus von {count} Teil", "Mischmodus von {count} Teilen"] },
  { code: "draw.export.blur", en: ["blur or shadow of {count} part", "blur or shadow of {count} parts"], de: ["Weichzeichnung oder Schatten von {count} Teil", "Weichzeichnung oder Schatten von {count} Teilen"] },
  { code: "draw.export.colour", en: ["exact colour of {count} part", "exact colour of {count} parts"], de: ["genaue Farbe von {count} Teil", "genaue Farbe von {count} Teilen"] },
  { code: "drawing.notice.epsRasterised", en: ["{count} part was exported as an image because EPS has no transparency.", "{count} parts were exported as images because EPS has no transparency."], de: ["{count} Teil wurde als Bild exportiert, weil EPS keine Transparenz kennt.", "{count} Teile wurden als Bilder exportiert, weil EPS keine Transparenz kennt."] },
  { code: "drawing.notice.layerRasterised", en: ["{count} blurred part was exported as an image.", "{count} blurred parts were exported as images."], de: ["{count} weichgezeichneter Teil wurde als Bild exportiert.", "{count} weichgezeichnete Teile wurden als Bilder exportiert."] },
  { code: "drawing.notice.textOutlined", en: ["{count} text was exported as shapes and can no longer be selected or edited.", "{count} texts were exported as shapes and can no longer be selected or edited."], de: ["{count} Text wurde als Form exportiert und lässt sich nicht mehr auswählen oder bearbeiten.", "{count} Texte wurden als Formen exportiert und lassen sich nicht mehr auswählen oder bearbeiten."] },
  { code: "drawing.notice.textNeedsFont", en: ["{count} text needs its font on the other computer and can look different there.", "{count} texts need their fonts on the other computer and can look different there."], de: ["{count} Text braucht seine Schrift auf dem anderen Rechner und kann dort anders aussehen.", "{count} Texte brauchen ihre Schriften auf dem anderen Rechner und können dort anders aussehen."] },
  { code: "drawing.notice.imageUnsmoothed", en: ["{count} image is not smoothed and can look blocky when enlarged.", "{count} images are not smoothed and can look blocky when enlarged."], de: ["{count} Bild wird nicht geglättet und kann vergrößert pixelig wirken.", "{count} Bilder werden nicht geglättet und können vergrößert pixelig wirken."] },
  { code: "drawing.notice.patternUnsmoothed", en: ["{count} image pattern is not smoothed and can look blocky when enlarged.", "{count} image patterns are not smoothed and can look blocky when enlarged."], de: ["{count} Bildmuster wird nicht geglättet und kann vergrößert pixelig wirken.", "{count} Bildmuster werden nicht geglättet und können vergrößert pixelig wirken."] },
  { code: "drawing.notice.conicStepped", en: ["{count} conic gradient was exported in one-degree steps and can show bands.", "{count} conic gradients were exported in one-degree steps and can show bands."], de: ["{count} Kegelverlauf wurde in Schritten von einem Grad exportiert und kann Streifen zeigen.", "{count} Kegelverläufe wurden in Schritten von einem Grad exportiert und können Streifen zeigen."] },
  { code: "drawing.notice.rasterReduced", en: ["{count} image area was exported at a lower resolution because it is very large.", "{count} image areas were exported at a lower resolution because they are very large."], de: ["{count} Bildbereich wurde in geringerer Auflösung exportiert, weil er sehr groß ist.", "{count} Bildbereiche wurden in geringerer Auflösung exportiert, weil sie sehr groß sind."] },
  { code: "drawing.notice.transparencyFilled", en: ["Transparent areas were filled with white because JPEG has no transparency.", "Transparent areas were filled with white because JPEG has no transparency."], de: ["Durchsichtige Bereiche wurden weiß ausgefüllt, weil JPEG keine Transparenz kennt.", "Durchsichtige Bereiche wurden weiß ausgefüllt, weil JPEG keine Transparenz kennt."] },
  { code: "drawing.notice.transparencyFlattened", en: ["Half-transparent areas became either opaque on white or fully transparent because GIF has no partial transparency.", "Half-transparent areas became either opaque on white or fully transparent because GIF has no partial transparency."], de: ["Halbdurchsichtige Bereiche wurden entweder auf Weiß deckend oder ganz durchsichtig, weil GIF keine Teiltransparenz kennt.", "Halbdurchsichtige Bereiche wurden entweder auf Weiß deckend oder ganz durchsichtig, weil GIF keine Teiltransparenz kennt."] },
];

const RULE: Readonly<Record<string, readonly string[]>> = rule.formats;
const AREA = rule.halfTransparentArea;
const LOSS = "draw.export.";

/** ➕️ Adds `count` to one code. */
function add(counts: Counts, code: string, count: number): void {
  if (count > 0) counts[code] = (counts[code] ?? 0) + count;
}

/** 🧅️ Counts one exported layer; a hidden layer is reported alone. */
export function layerLosses(layer: LayerFacts, counts: Counts): void {
  if (!layer.visible) return add(counts, "draw.export.hiddenLayer", 1);
  add(counts, "draw.export.image", Number(layer.image));
  add(counts, "draw.export.gradientOrPatternFill", Number(layer.gradientOrPatternFill));
  add(counts, "draw.export.strokeDetail", Number(layer.stroked));
}

/** 🔍️ Counts what a writer may simplify of one visible scene node. */
export function nodeNotices(node: NodeFacts, counts: Counts): void {
  add(counts, "drawing.notice.textOutlined", Number(node.text));
  add(counts, "drawing.notice.textNeedsFont", Number(node.text));
  add(counts, "drawing.notice.imageUnsmoothed", Number(node.image));
  add(counts, "drawing.notice.patternUnsmoothed", node.patterns);
  add(counts, "drawing.notice.conicStepped", node.conic);
  add(counts, "drawing.notice.layerRasterised", Number(node.blurStarts));
  add(counts, "draw.export.opacity", Number(node.faded));
  add(counts, "draw.export.blendMode", Number(node.blended));
  add(counts, "draw.export.blur", Number(node.softened));
  add(counts, "draw.export.colour", Number(node.recoloured));
}

/** 🫥️ The notice kind an export of this format earns for a straight-alpha RGBA image `width` pixels wide; `transparent: false` was painted white by choice and earns none.
 * JPEG asks for one pixel that is not opaque, GIF for a square of the rule's side whose alphas all lie in the rule's band: an anti-aliased edge is at most two pixels thick and never fills one. */
export function alphaNotice(format: string, transparent: boolean, pixels: ArrayLike<number>, width: number): "transparencyFilled" | "transparencyFlattened" | undefined {
  if (!transparent || (format !== "jpg" && format !== "gif")) return undefined;
  const count = pixels.length / 4;
  const alpha = (at: number) => pixels[at * 4 + 3]!;
  const half = (at: number) => alpha(at) >= AREA.minimumAlpha && alpha(at) <= AREA.maximumAlpha;
  const square = (corner: number) => (corner % width) + AREA.side <= width && corner + (AREA.side - 1) * width < count && Array.from({ length: AREA.side * AREA.side }, (_, at) => corner + Math.floor(at / AREA.side) * width + (at % AREA.side)).every(half);
  for (let at = 0; at < count; at += 1) {
    if (format === "jpg" && alpha(at) < 255) return "transparencyFilled";
    if (format === "gif" && square(at)) return "transparencyFlattened";
  }
  return undefined;
}

/** 🚦️ The counts an export of this format says: everything inherent in the format is left out by the rule. */
export function saidCounts(format: string, counts: Counts): Counts {
  return Object.fromEntries((RULE[format] ?? []).filter((code) => counts[code]).map((code) => [code, counts[code]!]));
}

/** 🗂️ What an export of these layers says about them: all of them, or the selected ones with their descendants. */
export function documentLosses(layers: readonly LossLayer[], format: string, selection: readonly string[]): Counts {
  const counts: Counts = {};
  const visit = (layer: LossLayer, inherited: boolean): void => {
    const chosen = inherited || selection.includes(layer.id);
    const fill = layer.attributes.fill?.kind;
    if (chosen) layerLosses({ visible: layer.visible, image: layer.kind === "image", gradientOrPatternFill: fill !== undefined && fill !== "solid", stroked: layer.attributes.stroke !== null }, counts);
    if (layer.visible) for (const child of layer.children ?? []) visit(child, chosen);
  };
  for (const layer of layers) visit(layer, selection.length === 0);
  return saidCounts(format, counts);
}

/** 🔤️ The counts in words: the losses as one list, then each writer notice as its own sentence; none when nothing is counted. */
function said(counts: readonly (readonly [string, number])[]): NoticeText | undefined {
  const words = (locale: "en" | "de") => {
    const list: string[] = [];
    const sentences: string[] = [];
    for (const row of EXPORT_NOTICES) {
      const count = counts.reduce((sum, [code, number]) => (code === row.code ? sum + number : sum), 0);
      if (count > 0) (row.code.startsWith(LOSS) ? list : sentences).push(row[locale][count === 1 ? 0 : 1].replace("{count}", String(count)));
    }
    if (list.length) sentences.unshift((locale === "en" ? "Not carried over: {list}." : "Nicht übernommen: {list}.").replace("{list}", list.join(", ")));
    return sentences.join(" ");
  };
  const en = words("en");
  return en ? { en, de: words("de") } : undefined;
}

/** 📣️ The notice of one code and its number; none for zero or a code no export reports. */
export function exportNotice(code: string, count: number): Notice | undefined {
  const text = said([[code, count]]);
  return text && { code, params: { count: String(count) }, text };
}

/** 🧵️ Joins the notices of one export into one message in both languages. */
export function exportSentence(notices: readonly Notice[]): NoticeText | undefined {
  return said(notices.map((notice) => [notice.code, Number(notice.params.count)] as const));
}
