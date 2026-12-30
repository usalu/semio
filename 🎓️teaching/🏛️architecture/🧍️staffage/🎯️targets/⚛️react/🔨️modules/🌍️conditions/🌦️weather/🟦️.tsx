import { weatherDay } from "../../../../../🔨️modules/🌍️climate/🟦️.ts";
/** 🌦️ What the reader sets against the normals of the day — temperature, rain, cloud, wind, lying snow, watering, shelter — each with its way back to the normal, and the values of the day.
 *
 * @see ../../🎛️viewer/🌬️air/🟦️.tsx — the row every number is set with
 */
import type { WeatherNormals } from "../../../../../🧬️schema/🌍️climate/🟦️.ts";
import { useMemo, type ReactElement } from "react";
import { formatNumber } from "@teaching/staffage";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { PER_CENT, type Quantity } from "../../🌤️environments/🟦️.ts";
import { QuantityRow } from "../../🎛️viewer/🌬️air/🟦️.tsx";
import { Bar, Cell, CheckField, Segmented } from "../../🪟️chrome/🟦️.tsx";
import { SHELTERS, type Conditions, type Weather } from "../🟦️.ts";
import { useSeasonAir } from "../📡️live/🟦️.ts";
import type { Engine } from "../🪝️season/🟦️.ts";

const same = (value: number): number => value;
const quantity = (key: string, min: number, max: number, step: number, digits: number, unit: string, convert: Partial<Pick<Quantity, "shown" | "stored">> = {}): Quantity => ({ key, param: key, attribute: key, min, max, step, digits, unit, shown: same, stored: same, ...convert });

/** 🌦️ The numbers of the weather; snow is shown in centimetres and kept in metres. */
export const WEATHER_QUANTITIES = {
  anomalyK: quantity("anomalyK", -10, 10, 0.5, 1, "K"),
  rainShare: quantity("rainShare", 0, 300, 5, 0, "%", PER_CENT),
  rainMm: quantity("rainMm", 0, 500, 0.1, 1, "mm"),
  cloud: quantity("seasonCloud", 0, 100, 1, 0, "%", PER_CENT),
  windMS: quantity("seasonWind", 0, 30, 0.5, 1, "m/s"),
  snowM: quantity("snowM", 0, 200, 1, 0, "cm", { shown: (stored) => stored * 100, stored: (shown) => shown / 100 }),
} as const;

const without = (weather: Weather, key: "rainMm" | "cloud" | "windMS" | "snowM"): Weather => {
  const { [key]: _dropped, ...rest } = weather;
  return rest;
};

/** 🌦️ The weather controls. */
export function WeatherControls(props: { readonly conditions: Conditions; readonly engine: Engine | null; readonly normals?: WeatherNormals; readonly house?: boolean; readonly onWeather: (weather: Weather) => void }): ReactElement {
  const { conditions, engine, normals, house, onWeather } = props;
  const { t, language } = useArchive();
  const [follow, setFollow] = useSeasonAir();
  const { place, day, weather } = conditions;
  const ready = engine !== null && (normals !== undefined || engine.stations().length > 0);
  const site = useMemo(() => (ready ? engine!.siteClimate(place, weather, normals, day) : null), [ready, place, normals, JSON.stringify(weather), weatherDay(weather, day)]);
  const normal = useMemo(() => (ready ? engine!.siteClimate(place, without(without(without(weather, "cloud"), "windMS"), "snowM"), normals, day) : null), [ready, place, normals, weather.anomalyK, weather.rainShare, weather.rainMm, weather.irrigated, weather.shelter, weather.rainMm === undefined ? undefined : day]);
  const rainNormal = useMemo(() => (ready && weather.rainMm !== undefined ? engine!.siteClimate(place, without(weather, "rainMm"), normals) : site), [ready, engine, place, normals, JSON.stringify(weather), site]);
  const today = site?.days[day - 1];
  const fallback = normal?.days[day - 1];
  const optional = (key: "cloud" | "windMS" | "snowM"): ReactElement => (
    <QuantityRow entry={WEATHER_QUANTITIES[key]} value={weather[key] ?? fallback?.[key] ?? 0} fallback={fallback?.[key] ?? 0} changed={weather[key] !== undefined} onChange={(value) => onWeather(value === undefined ? without(weather, key) : { ...weather, [key]: value })} t={t} language={language} />
  );
  const number = (value: number, digits: number, unit: string): string => `${formatNumber(value, digits, language)} ${unit}`;
  const values = today === undefined || engine === null ? [] : [
    [t("season.valueMin"), number(today.minC, 1, "°C")],
    [t("season.valueMax"), number(today.maxC, 1, "°C")],
    [t("season.valueRain"), number(house ? weather.rainMm ?? today.rainMm : today.rainMm, 1, "mm")],
    [t("season.valueHumidity"), number(today.humidity * 100, 0, "%")],
    [t("season.valueDaylight"), number(engine.dayLengthHours(place.latitude, day), 1, "h")],
  ];
  return (
    <>
      {values.length === 0 ? null : (
        <Cell>
          <dl aria-label={t("season.values")} data-season-values="" className="m-0 grid w-full grid-cols-[repeat(auto-fit,minmax(5.5rem,1fr))] gap-single">
            {values.map(([name, value]) => (
              <div key={name} className="min-w-0">
                <dt className="text-[0.6rem] uppercase tracking-wide text-muted-foreground">{name}</dt>
                <dd className="m-0 font-mono text-xs">{value}</dd>
              </div>
            ))}
          </dl>
        </Cell>
      )}
      <QuantityRow entry={WEATHER_QUANTITIES.anomalyK} value={weather.anomalyK} fallback={0} changed={weather.anomalyK !== 0} onChange={(value) => onWeather({ ...weather, anomalyK: value ?? 0 })} t={t} language={language} />
      <QuantityRow entry={WEATHER_QUANTITIES.rainShare} value={weather.rainShare} fallback={1} changed={weather.rainShare !== 1} onChange={(value) => onWeather({ ...weather, rainShare: value ?? 1 })} t={t} language={language} />
      {house ? <QuantityRow entry={WEATHER_QUANTITIES.rainMm} value={weather.rainMm ?? today?.rainMm ?? 0} fallback={rainNormal?.days[day - 1]?.rainMm ?? 0} changed={weather.rainMm !== undefined} preserveFallback onChange={(value) => onWeather(value === undefined ? without(weather, "rainMm") : { ...weather, rainMm: value })} t={t} language={language} /> : null}
      {optional("cloud")}
      {optional("windMS")}
      {optional("snowM")}
      {house ? null : <Segmented label={t("season.shelter")} value={weather.shelter} onChange={(shelter) => onWeather({ ...weather, shelter })} options={SHELTERS.map((shelter) => ({ value: shelter, label: t(`season.shelter.${shelter}`) }))} />}
      <Bar>
        <CheckField label={t("season.watering")} checked={weather.irrigated} onChange={(irrigated) => onWeather({ ...weather, irrigated })} />
        <CheckField label={t("season.airFollows")} checked={follow} onChange={setFollow} />
      </Bar>
    </>
  );
}
