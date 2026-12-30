/** 🎚️ The state of a season transform, what every tissue and part looks like in it and the materials it dresses them in.
 *
 * @see ../../../🧬️schema/🍂️season/🟦️.ts — `Look`, `StageBody`, `WeatherBody`
 */
import type { Asset, Material, Slug } from "../../../🧬️schema/🟦️.ts";
import type { Course, Season, StageBody, WeatherLook } from "../../../🧬️schema/🍂️season/🟦️.ts";
import { mix } from "../../🎨️depiction/🖍️palette/🟦️.ts";
import { hashOf } from "../🧫️tissue/🟦️.ts";

/** 🕰️ Where a plant is in its year and what the weather does to it: the stage of the habitat calendar, the progress through it and the strength of snow, drought and frost, each 0..1. */
export type SeasonState = { readonly stage: Slug; readonly progress: number; readonly snow: number; readonly drought: number; readonly frost: number };

/** 🪜️ The number of steps progress and weather strengths are quantised to. */
export const SEASON_STEPS = 8;

/** 🌦️ The kinds of weather of a season file, in the order they are applied. */
export const WEATHER_KINDS = ["snow", "drought", "frost"] as const;

const eighths = (value: number): number => Math.round(Math.min(1, Math.max(0, value)) * SEASON_STEPS);

/** 🧮️ A state with progress and weather strengths quantised to eighths, so nearly equal states are one. */
export const quantised = ({ stage, progress, snow, drought, frost }: SeasonState): SeasonState => ({ stage, progress: eighths(progress) / SEASON_STEPS, snow: eighths(snow) / SEASON_STEPS, drought: eighths(drought) / SEASON_STEPS, frost: eighths(frost) / SEASON_STEPS });

/** 🔑️ The memo key of a quantised state. */
export const stateKey = ({ stage, progress, snow, drought, frost }: SeasonState): string => `${stage} ${progress} ${snow} ${drought} ${frost}`;

/** 📈️ A course at a progress: its values stand evenly spread over the stage, straight in between. */
export function courseAt(course: Course, progress: number): number {
  if (typeof course === "number") return course;
  const at = Math.min(1, Math.max(0, progress)) * (course.length - 1);
  const i = Math.min(course.length - 2, Math.floor(at));
  return course[i]! + (course[i + 1]! - course[i]!) * (at - i);
}

/** 🎨️ A course of materials at a progress: its values stand evenly spread over the stage, blended by eighths in between. */
export function materialAt(palette: Palette, materials: readonly Slug[], progress: number): Slug {
  const at = Math.min(1, Math.max(0, progress)) * (materials.length - 1);
  const i = Math.min(materials.length - 2, Math.floor(at));
  return palette.blend(materials[i]!, materials[i + 1]!, Math.round((at - i) * SEASON_STEPS));
}

/** 👗️ How much of a tissue or part is there, how large, and the material that replaces the own material of a solid. */
export type Appearance = { readonly share: number; readonly size: number; readonly girth: number; readonly dress: (own: Slug) => Slug; readonly weather?: true };

/** 🎨️ The materials of a plant through its seasons: its own with their daylight colour, the seasonal ones and the blends made on the way. */
export class Palette {
  private readonly known = new Map<Slug, Material>();
  private readonly blends: Material[] = [];
  private readonly ends = new Map<Slug, { readonly from: Slug; readonly to: Slug; readonly step: number }>();
  readonly base: readonly Material[];

  constructor(own: readonly Material[], season: Season) {
    this.base = [...own.map((m) => (season.colours[m.id] === undefined ? m : { ...m, colour: season.colours[m.id]! })), ...season.materials];
    for (const material of this.base) this.known.set(material.id, material);
  }

  /** 🗃️ Every material used so far: the base ones and the blends. */
  get materials(): Material[] {
    return [...this.base, ...this.blends];
  }

  /** 🔎️ A material by id; throws for an id no material has. */
  of(id: Slug): Material {
    const found = this.known.get(id);
    if (found === undefined) throw new Error(`unknown material "${id}" of a season`);
    return found;
  }

  /** 🧭️ The plain materials a material stands nearest to, the nearer one first: itself, or the ends of a blend. */
  nearest(id: Slug): readonly Slug[] {
    const blend = this.ends.get(id);
    if (blend === undefined) return [id];
    const [near, far] = 2 * blend.step < SEASON_STEPS ? [blend.from, blend.to] : [blend.to, blend.from];
    return [...this.nearest(near), ...this.nearest(far)];
  }

  /** 🧉️ The material `step` eighths of the way from one to another, colour mixed linearly in sRGB; its id is stable per pair and step. */
  blend(from: Slug, to: Slug, step: number): Slug {
    if (step <= 0 || from === to) return from;
    if (step >= SEASON_STEPS) return to;
    const plain = `${from}-to-${to}-${step}`;
    const id = plain.length <= 64 ? plain : `blend-${hashOf(plain).toString(16)}-${step}`;
    if (!this.known.has(id)) {
      const [a, b, t] = [this.of(from), this.of(to), step / SEASON_STEPS];
      const number = (x: number | undefined, y: number | undefined): number | undefined => (x === undefined && y === undefined ? undefined : (x ?? y!) + ((y ?? x!) - (x ?? y!)) * t);
      const colour = a.colour === undefined || b.colour === undefined ? (b.colour ?? a.colour) : mix(a.colour, b.colour, t);
      const opacity = a.opacity === undefined && b.opacity === undefined ? undefined : number(a.opacity ?? 1, b.opacity ?? 1);
      const solarAbsorptivity = number(a.solarAbsorptivity, b.solarAbsorptivity);
      const made: Material = {
        ...a,
        id,
        title: { en: `${a.title.en} → ${b.title.en}`, de: `${a.title.de} → ${b.title.de}` },
        emissivity: number(a.emissivity, b.emissivity)!,
        ...(solarAbsorptivity === undefined ? {} : { solarAbsorptivity }),
        ...(colour === undefined ? {} : { colour }),
        ...(opacity === undefined ? {} : { opacity }),
      };
      this.known.set(id, made);
      this.ends.set(id, { from, to, step });
      this.blends.push(made);
    }
    return id;
  }
}

/** 🧍️ The pose a state is shown in by default: that of the strongest weather of at least half strength that names one, else that of the stage; `undefined` where the season names none. */
export function poseOf(season: Season, state: SeasonState): Slug | undefined {
  let [pose, most] = [season.stages.find((candidate) => candidate.stage === state.stage)?.pose, 0];
  for (const kind of WEATHER_KINDS) {
    const named = season.weather[kind]?.pose;
    if (named !== undefined && state[kind] >= 0.5 && state[kind] > most) [pose, most] = [named, state[kind]];
  }
  return pose;
}

/** 🌧️ An appearance under weather of a strength: factors on share, size and girth, and its material blended in as far as the `tint` of the look allows. */
function weathered(now: Appearance, look: WeatherLook, strength: number, palette: Palette): Appearance {
  const { dress } = now;
  const { material, tint = 1 } = look;
  return {
    share: Math.min(1, now.share * (1 + (look.share - 1) * strength)),
    size: now.size * (1 + (look.size - 1) * strength),
    girth: now.girth * (1 + ((look.girth ?? 1) - 1) * strength),
    dress: material === undefined ? dress : (own) => palette.blend(dress(own), material, Math.round(strength * tint * SEASON_STEPS)),
  };
}

/** 🌺️ The kinds of thermal region whose material is leaf or flower. */
export const LEAFY_KINDS = /foliage|flower|blossom|petal|leaf/;

const channels = (colour: string): readonly number[] => [1, 3, 5].map((i) => Number.parseInt(colour.slice(i, i + 2), 16));

/** 👪️ The tissue each leaf or flower part takes its weather from: the one whose daylight colour lies nearest to that of the material most of the part's solids are made of. Parts of other regions have none. */
export function heirsOf(asset: Pick<Asset, "thermal">, season: Pick<Season, "parts" | "tissues" | "colours" | "materials">): ReadonlyMap<Slug, Slug> {
  const leafy = new Set(asset.thermal.regions.filter((region) => LEAFY_KINDS.test(region.kind)).map((region) => region.id));
  const colourOf = (id: Slug): readonly number[] | undefined => {
    const colour = season.colours[id] ?? season.materials.find((material) => material.id === id)?.colour;
    return colour === undefined ? undefined : channels(colour);
  };
  const heirs = new Map<Slug, Slug>();
  for (const part of season.parts) {
    if (part.region === undefined || !leafy.has(part.region)) continue;
    const counts = new Map<Slug, number>();
    for (const solid of part.scales["50"].body) counts.set(solid.material, (counts.get(solid.material) ?? 0) + 1);
    const own = [...counts].sort((a, b) => b[1] - a[1])[0];
    const colour = own === undefined ? undefined : colourOf(own[0]);
    if (colour === undefined) continue;
    let [heir, nearest]: [Slug | undefined, number] = [undefined, Infinity];
    for (const tissue of season.tissues)
      for (const material of tissue.materials) {
        const other = colourOf(material);
        const far = other === undefined ? Infinity : Math.hypot(colour[0]! - other[0]!, colour[1]! - other[1]!, colour[2]! - other[2]!);
        if (far < nearest) [heir, nearest] = [tissue.id, far];
      }
    if (heir !== undefined) heirs.set(part.id, heir);
  }
  return heirs;
}

/** 👗️ The appearance of every tissue and part of a season in a quantised state: the stage first, then each weather at its strength. A part that is not listed is absent; a part of a `tissue` is shown with the share and size of that tissue. A part a weather adds shows only in the `stages` the weather names for it, if it names any. A shown part takes the `looks` a weather gives it, else the look that weather gives the tissue `heirs` names for it. */
export function appearancesOf(season: Season, state: SeasonState, palette: Palette, heirs: ReadonlyMap<Slug, Slug> = new Map()): { readonly tissues: ReadonlyMap<Slug, Appearance>; readonly parts: ReadonlyMap<Slug, Appearance> } {
  const stage: StageBody | undefined = season.stages.find((candidate) => candidate.stage === state.stage);
  if (stage === undefined) throw new Error(`season of "${season.asset}" has no stage "${state.stage}"; stages: ${season.stages.map((s) => s.stage).join(", ")}`);
  const step = Math.round(state.progress * SEASON_STEPS);
  const lookOf = (look: StageBody["tissues"][string] | undefined): Appearance => {
    if (look === undefined) return { share: 1, size: 1, girth: 1, dress: (own) => own };
    const material = look.material === undefined ? undefined : typeof look.material === "string" ? look.material : materialAt(palette, look.material, step / SEASON_STEPS);
    return { share: Math.min(1, courseAt(look.share, state.progress)), size: courseAt(look.size, state.progress), girth: courseAt(look.girth ?? 1, state.progress), dress: material === undefined ? (own) => own : () => material };
  };
  const tissues = new Map(season.tissues.map((tissue) => [tissue.id, lookOf(stage.tissues[tissue.id])]));
  const parts = new Map(Object.entries(stage.parts).map(([id, look]) => [id, lookOf(look)]));
  for (const kind of WEATHER_KINDS) {
    const strength = state[kind];
    const body = season.weather[kind];
    if (strength <= 0 || body === undefined) continue;
    for (const [id, look] of Object.entries(body.tissues)) {
      const now = tissues.get(id);
      if (now !== undefined) tissues.set(id, weathered(now, look, strength, palette));
    }
    for (const id of body.parts) {
      if (body.stages?.[id]?.includes(state.stage) === false) continue;
      const now = parts.get(id);
      parts.set(id, { share: Math.max(now?.share ?? 0, strength), size: now?.size ?? 1, girth: now?.girth ?? 1, dress: now?.dress ?? ((own) => own), ...(now === undefined || now.weather === true ? { weather: true as const } : {}) });
    }
    for (const [id, now] of parts) {
      const look = body.looks?.[id] ?? (now.weather === true ? undefined : body.tissues[heirs.get(id) ?? ""]);
      if (look !== undefined) parts.set(id, { ...weathered(now, look, strength, palette), ...(now.weather === true ? { weather: true as const } : {}) });
    }
  }
  for (const part of season.parts) {
    const [now, host] = [parts.get(part.id), part.tissue === undefined ? undefined : tissues.get(part.tissue)];
    if (now !== undefined && host !== undefined) parts.set(part.id, { ...now, share: now.share * host.share, size: now.size * host.size });
  }
  return { tissues, parts };
}
