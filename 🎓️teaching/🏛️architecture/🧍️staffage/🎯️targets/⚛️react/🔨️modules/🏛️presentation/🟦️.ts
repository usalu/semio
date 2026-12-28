/** 🏛️ How a category presents its assets: the viewer its asset page opens with, whether that opening view rests, the viewpoint its previews are drawn from and the grid its cards stand in. A category without an entry keeps the archive's defaults.
 * @see ../🗺️routing/🟦️.ts — the address carries only what differs from these defaults */
import type { CategoryId, Viewpoint } from "@teaching/staffage";
import { DEFAULT_VIEWER, type ViewerState } from "../🗺️routing/🟦️.ts";

/** 🧾️ One category's presentation: `rest` opens in the default pose instead of playing the default clip, `card` is the viewpoint of every preview (`null`: the reader's), `grid` the desktop grid of the category page (`null`: the archive's). */
export type CategoryPresentation = {
  readonly viewer: Partial<Pick<ViewerState, "view" | "viewpoint">>;
  readonly rest: boolean;
  readonly card: Viewpoint | null;
  readonly grid: { readonly columns: number; readonly rowMinPx: number } | null;
};

const PLAIN: CategoryPresentation = { viewer: {}, rest: false, card: null, grid: null };

const TABLE: Readonly<Partial<Record<CategoryId, CategoryPresentation>>> = {
  houses: { viewer: { view: "light-solid", viewpoint: "model" }, rest: true, card: "axonometric", grid: { columns: 2, rowMinPx: 352 } },
};

/** 🔎️ The presentation of a category. */
export const presentationOf = (category: CategoryId): CategoryPresentation => TABLE[category] ?? PLAIN;

/** 🌱️ The viewer a reader first sees on an asset page of a category. */
export const defaultViewerOf = (category: CategoryId): ViewerState => ({ ...DEFAULT_VIEWER, ...presentationOf(category).viewer });
