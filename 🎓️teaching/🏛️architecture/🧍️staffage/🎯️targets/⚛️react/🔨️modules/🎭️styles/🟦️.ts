/** 🎭️ The style dimension of the viewer: which styles an asset offers for a representation and a scale, and why one is not offered.
 *
 * A style is offered when the manifest lists it for the asset, the representation is a drawing (the measured views `thermal`, `forces` and `moments` always show the realistic model), and the loaded rendition covers the scale with the `validRange` of one of its representations. The axonometric drawing and the 3D model are made from the `volumes` of the rendition, so there the scale must also be one the rendition has handcrafted volumes for.
 * Nothing is substituted: a style that is not offered is disabled with the reason, and the drawing stays realistic until the reader chooses another. While a rendition is still loading it is offered, so the choice never waits for the network.
 *
 * @see ../📚️catalog/🟦️.ts — where style documents and renditions are loaded
 * @see ../../../../📐️style-contract.md — the contract of styles and renditions
 */
import { STYLE_IDS } from "@teaching/staffage";
import type { RenditionDocument, Slug, Style, StyleId, Styling, View } from "@teaching/staffage";
import type { Translate } from "../🌐️i18n/🟦️.ts";

/** 📖️ One entry of the style registry: names and summary, and whether it is the asset itself or a rendition file. */
export type StyleEntry = Style;

/** 🖼️ A rendition file of one asset in one style. */
export type RenditionFile = RenditionDocument;

/** 🔄️ How far the rendition of one asset in one style has come. */
export type RenditionState = { readonly state: "loading" | "ready" | "failed"; readonly document?: RenditionFile };

/** 🔑️ The key of a rendition in the snapshot of the catalog. */
export const renditionKey = (asset: Slug, style: StyleId): string => `${asset}/${style}`;

/** 🌱️ The style a reader starts with: the asset itself. */
export const REALISTIC: StyleId = "realistic";

/** 📊️ The representations that are measured, not drawn: they always show the realistic model. */
export const MEASURED_VIEWS: readonly View[] = ["thermal", "forces", "moments"];

/** ❓️ Whether a view is a drawing a style applies to. */
export const isStyled = (view: View): boolean => !MEASURED_VIEWS.includes(view);

/** 🚫️ Why a style is not offered: the representation is measured, the asset has no rendition, the rendition does not cover the scale, or the file could not be read. */
export type StyleUnavailable = { readonly why: "analytic" } | { readonly why: "none" } | { readonly why: "failed" } | { readonly why: "range"; readonly scales: readonly number[] } | { readonly why: "volume"; readonly scales: readonly number[] };

/** 🧊️ Whether a viewpoint is made from the volumes of the asset: the axonometric drawing and the interactive 3D model. */
export const isSolid = (viewpoint: string | undefined): boolean => viewpoint === "axonometric" || viewpoint === "model";

/** 🔢️ The scales a rendition has handcrafted volumes for, finest first. */
export const volumeScalesOf = (rendition: RenditionFile): readonly number[] => Object.keys(rendition.rendition.volumes ?? {}).map(Number).sort((a, b) => a - b);

/** 🔢️ The scales a rendition has handcrafted drawings for, finest first. */
export const drawnScalesOf = (rendition: RenditionFile): readonly number[] => Object.keys(rendition.rendition.representations).map(Number).sort((a, b) => a - b);

/** 🧮️ Whether `style` is offered for `view` and `scale` of an asset that lists `listed` in the manifest; `null` when offered. */
export function styleUnavailable(input: { readonly style: StyleId; readonly view: View; readonly viewpoint?: string; readonly scale: number; readonly listed: readonly StyleId[]; readonly rendition?: RenditionState }): StyleUnavailable | null {
  const { style, view, scale, listed, rendition } = input;
  if (style === REALISTIC) return null;
  if (!isStyled(view)) return { why: "analytic" };
  if (!listed.includes(style)) return { why: "none" };
  if (rendition?.state === "failed") return { why: "failed" };
  if (rendition?.state !== "ready" || rendition.document === undefined) return null;
  if (isSolid(input.viewpoint) && !volumeScalesOf(rendition.document).includes(scale)) return { why: "volume", scales: volumeScalesOf(rendition.document) };
  const ranges = Object.values(rendition.document.rendition.representations).flatMap((representation) => (representation === undefined ? [] : [representation.validRange]));
  if (ranges.some((range) => range.minDenominator <= scale && scale <= range.maxDenominator)) return null;
  return ranges.length === 0 ? { why: "none" } : { why: "range", scales: drawnScalesOf(rendition.document) };
}

/** 🗣️ The reason in words. */
export function styleReason(t: Translate, name: string, scale: number, unavailable: StyleUnavailable): string {
  switch (unavailable.why) {
    case "analytic":
      return t("style.reason.analytic");
    case "none":
      return t("style.reason.none", { name });
    case "failed":
      return t("style.failed", { name });
    case "range":
      return t("style.reason.range", { name, scales: unavailable.scales.map((one) => `1:${one}`).join(", "), scale });
    case "volume":
      return unavailable.scales.length === 0 ? t("style.reason.none", { name }) : t("style.reason.volume", { name, scales: unavailable.scales.map((one) => `1:${one}`).join(", "), scale });
  }
}

/** 🏷️ The own name of a style in the language of the page. */
export const styleName = (t: Translate, style: StyleId): string => t(`style.${style}`);

/** 🎯️ The style a drawing really uses: the chosen one when it is offered and, if it is a rendition, loaded; else the realistic asset (shown while a rendition is still loading). */
export const drawnStyle = (input: Parameters<typeof styleUnavailable>[0]): StyleId => (input.style === REALISTIC || (styleUnavailable(input) === null && input.rendition?.state === "ready") ? input.style : REALISTIC);

/** 🎭️ Every style, in the order the controls list them. */
export const STYLES: readonly StyleId[] = STYLE_IDS;
const preparedStyles = new WeakMap<RenditionFile, Styling>();

/** 🧩️ What the evaluation needs to draw an asset in `style`: its registry entry with the loaded rendition; `undefined` for realistic, and for a rendition that is not loaded (the drawing is then realistic). */
export function stylingOf(registry: readonly StyleEntry[], style: StyleId, rendition: RenditionState | undefined): Styling | undefined {
  const entry = registry.find((candidate) => candidate.id === style);
  const document = rendition?.state === "ready" ? rendition.document : undefined;
  if (entry?.rendition !== "file" || document === undefined) return undefined;
  const existing = preparedStyles.get(document);
  if (existing?.style === entry) return existing;
  const styling = { style: entry, rendition: document.rendition };
  preparedStyles.set(document, styling);
  return styling;
}
