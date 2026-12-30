/** 🌦️ Reanalysis weather references for the eight house design coordinates. */
import type { Monthly, WeatherNormals } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import { CLIMATE_MODEL } from "../../../../🌍️climate/🟦️.ts";
import { getHouseSite } from "../../🌍️context/🟦️.ts";
import source from "../🔣️normals.json";

type Reference = {
  readonly at: readonly [longitude: number, latitude: number];
  readonly sourceElevationM: number;
  readonly normals: WeatherNormals;
};

const references: Readonly<Record<string, Reference>> = source.sites as unknown as Readonly<Record<string, Reference>>;
const local = new Map<string, WeatherNormals>();

/** 🛰️ The published metadata and reference periods for the house weather source. */
export const houseWeatherDataset = source.dataset;

/** 🌡️ A design site's reference weather with temperatures adjusted from the grid elevation. */
export function houseWeatherNormals(id: string): WeatherNormals | undefined {
  const cached = local.get(id);
  if (cached !== undefined) return cached;
  const site = getHouseSite(id);
  const ref = Object.hasOwn(references, id) ? references[id] : undefined;
  if (!site || !ref) return undefined;
  const delta = (ref.sourceElevationM - site.elevationM) * CLIMATE_MODEL.lapseKPerM;
  const adjust = (months: Monthly): Monthly => months.map((temperature) => temperature + delta) as unknown as Monthly;
  const normals = { ...ref.normals, minC: adjust(ref.normals.minC), maxC: adjust(ref.normals.maxC) };
  local.set(id, normals);
  return normals;
}
