/** 🍂️ Typed twin of `🧬️schema/🍂️season/🔣️.json` (`semio.staffage-season/v1`): how the body of a plant changes from stage to stage of its year.
 *
 * A season file never repeats the plant. It names the tissues of the asset, adds handcrafted parts on the same rig (bare twigs, buds, catkins, blossom, fruit, snow) for every scale, and says for each stage of the habitat calendar which tissues and parts are there, how many, how large and in which colour. The drawings of a stage are the true views of its body.
 *
 * Schema-first: the JSON file is the source of truth; this module restates every `$defs` entry under the same name with `readonly` fields and no runtime dependency.
 *
 * @see ./🔣️.json — the normative contract
 * @see ../../🔨️modules/🍂️season/🟦️.ts — the transform that applies a stage to an asset
 */
import type { Material, ScaleDenominator, Shape, Slug, Text, VolumeSolid } from "../🟦️.ts";
import type { RenditionProvenance, RenditionStyleId } from "../🎭️style/🟦️.ts";

/** 🔖️ The document version of every season file. */
export const SEASON_SCHEMA_VERSION = "semio.staffage-season/v1" as const;

/** 📈️ A value of a stage: constant, or two to nine numbers standing evenly spread from the begin of the stage to its end, straight in between (`[0, 1, 0]` rises and falls, `[0, 0, 0, 1]` comes in the last third). */
export type Course = number | readonly number[];

/** 🧫️ A tissue of the asset: every solid of the body whose material is in `materials` and whose id starts with one of `ids` when present, and every shape of the drawings bound to those materials, to `regions`, or whose id starts with one of `strokes`. An entry of `ids` or `strokes` ending in `$` is a whole id. The tissues of a file are disjoint; what no tissue names stays as it is. */
export type Tissue = { readonly id: Slug; readonly title: Text; readonly materials: readonly Slug[]; readonly ids?: readonly string[]; readonly regions?: readonly Slug[]; readonly strokes?: readonly string[]; readonly pivot: "centre" | "base"; readonly segmented?: boolean };

/** 🖌️ A drawn mark of a part that is not the view of a solid (a vein, a bark line), per viewpoint. */
export type PartStrokes = { readonly elevation: readonly Shape[]; readonly front: readonly Shape[]; readonly plan: readonly Shape[] };

/** 🧱️ One scale of a part: its solids on the rig of the asset and the marks its drawings add. */
export type PartScale = { readonly body: readonly VolumeSolid[]; readonly strokes?: PartStrokes };

/** 🌼️ A handcrafted addition: `scales` holds every preset scale; an empty body states that the part is below the printable feature of that scale, and `decisions` says why. */
export type Part = { readonly id: Slug; readonly title: Text; readonly pivot: "centre" | "base"; readonly tissue?: Slug; readonly region?: Slug; readonly massKg: number; readonly scales: Readonly<Record<`${ScaleDenominator}`, PartScale>>; readonly decisions: Text };

/** 🎨️ How much of a tissue or part a stage shows: `share` of its solids 0..1, `size` of each solid about its pivot, `girth` of each organ across its bone axis (about the axis itself when the organ surrounds it, else about its point nearest the axis), and the material that dresses it, one or a course of two to nine blended through over the stage. */
export type Look = { readonly share: Course; readonly size: Course; readonly girth?: Course; readonly material?: Slug | readonly Slug[] };

/** 🌸️ The body of one stage of the habitat calendar (`title` is the calendar's): the look of every tissue (all of them) and of the parts it shows, and the pose it is shown in by default. */
export type StageBody = { readonly stage: Slug; readonly title: Text; readonly tissues: Readonly<Record<Slug, Look>>; readonly parts: Readonly<Record<Slug, Look>>; readonly pose?: Slug; readonly notes: Text };

/** 🌦️ What full weather does to a tissue or part: factors on share, size and girth, and a material it is blended towards, `tint` of the way (all the way without). */
export type WeatherLook = { readonly share: number; readonly size: number; readonly girth?: number; readonly material?: Slug; readonly tint?: number };

/** 🌨️ What weather does on top of a stage at full strength: factors on share, size and girth, a material to blend towards, parts it adds, factors on the parts shown (`looks`), the stages an added part is confined to (`stages`), and the pose shown from half strength on. */
export type WeatherBody = { readonly tissues: Readonly<Record<Slug, WeatherLook>>; readonly parts: readonly Slug[]; readonly stages?: Readonly<Record<Slug, readonly Slug[]>>; readonly looks?: Readonly<Record<Slug, WeatherLook>>; readonly pose?: Slug; readonly notes: Text };

/** 🎭️ The swatches a style paints the tissues, parts and materials of this file with, keyed by material id. */
export type SeasonSwatches = Readonly<Partial<Record<RenditionStyleId, Readonly<Record<Slug, Slug>>>>>;

/** 🍂️ The seasons of one plant. `poses` gives every pose that makes sense in any season a season-free title and must name the default pose: a seasoned asset offers only these (titled "<stage>, <pose>", described by the stage notes), every other pose stays evaluable as a key pose without its snow, carried and imposed loads. `summary` replaces an asset summary that names a season. `materials` are the seasonal materials added to those of the asset; each has a daylight `colour`. `colours` gives the asset's own materials their daylight colour. */
export type Season = {
  readonly asset: Slug;
  readonly provenance: RenditionProvenance;
  readonly poses: Readonly<Record<Slug, Text>>;
  readonly summary?: Text;
  readonly materials: readonly Material[];
  readonly colours: Readonly<Record<Slug, string>>;
  readonly tissues: readonly Tissue[];
  readonly parts: readonly Part[];
  readonly stages: readonly StageBody[];
  readonly weather: { readonly snow?: WeatherBody; readonly drought?: WeatherBody; readonly frost?: WeatherBody };
  readonly swatches: SeasonSwatches;
};

/** 📄️ A season file: `🗂️catalog/🌳️vegetation/<asset>/🍂️season/🔣️.json`. */
export type SeasonDocument = { readonly $schema: string; readonly version: typeof SEASON_SCHEMA_VERSION; readonly season: Season };
