/** 🌍️ Climate at any place: normals interpolated from reference stations, the daily weather of a year, the sun, the lying snow and the thermal environment of a day. Pure and deterministic.
 *
 * @see ../../🧬️schema/🌍️climate/🟦️.ts — the contract
 * @see https://gml.noaa.gov/grad/solcalc/solareqns.PDF — NOAA solar equations
 */
import type { Environment } from "../../🧬️schema/🟦️.ts";
import type { Conditions, Monthly, Normals, Shelter, Station, Weather, WeatherNormals } from "../../🧬️schema/🌍️climate/🟦️.ts";

/** 📅️ Days of the months of the common year. */
export const MONTH_DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] as const;

/** 🌤️ The weather that leaves the normals as they are. */
export const NORMAL_WEATHER: Weather = { anomalyK: 0, rainShare: 1, irrigated: false, shelter: "open" };

/** 🎚️ Constants of the interpolation, the shelters and the snow balance. */
export const CLIMATE_MODEL = {
  lapseKPerM: 0.0065,
  neighbours: 6,
  distancePower: 3,
  exactKm: 0.5,
  greenhouse: { floorC: 5, sunK: 4 },
  room: { coldC: 19, warmC: 22, spreadK: 1, humidity: [0.4, 0.55] },
  wateredMm: 100,
  snow: { fallBelowC: 1, meltMmPerK: 3, densityKgM3: 200, maxMm: 2000 },
} as const;

/** 🌡️ One day of the year. `rainMm` falls through the air onto the plant; `soilMm` is the water that reaches its soil: the rain, or {@link CLIMATE_MODEL}.wateredMm when it is watered or stands in a shelter. */
export type DayClimate = { readonly minC: number; readonly meanC: number; readonly maxC: number; readonly rainMm: number; readonly soilMm: number; readonly cloud: number; readonly humidity: number; readonly windMS: number; readonly snowM: number };

const RAD = Math.PI / 180;
const clamp = (value: number, low: number, high: number): number => (value < low ? low : value > high ? high : value);
const monthly = (value: (month: number) => number): Monthly => MONTH_DAYS.map((_, month) => value(month)) as unknown as Monthly;

/** 🌐️ Great-circle distance in kilometres. */
export function distanceKm(longitude1: number, latitude1: number, longitude2: number, latitude2: number): number {
  const a = Math.sin(((latitude2 - latitude1) * RAD) / 2) ** 2 + Math.cos(latitude1 * RAD) * Math.cos(latitude2 * RAD) * Math.sin(((longitude2 - longitude1) * RAD) / 2) ** 2;
  return 12742 * Math.asin(Math.min(1, Math.sqrt(a)));
}

const zonalC = (latitude: number, month: number): number => 27 - 40 * Math.sin(latitude * RAD) ** 2 - 14 * Math.sin(latitude * RAD) * Math.cos((2 * Math.PI * month) / 12);
const zonalColdC = (latitude: number): number => Math.min(zonalC(latitude, 0), zonalC(latitude, 6));

/** 📈️ The normals of any point: inverse-distance weighting of the nearest stations, temperatures reduced to sea level and moved along the zonal latitude gradient. A station's own point and elevation return its own normals. */
export function climateAt(stations: readonly Station[], longitude: number, latitude: number, elevationM: number): Normals {
  if (stations.length === 0) throw new Error("climateAt needs at least one station");
  const near = stations.map((station) => ({ station, km: distanceKm(longitude, latitude, station.at[0], station.at[1]) })).sort((a, b) => a.km - b.km);
  const exact = near[0]!.km < CLIMATE_MODEL.exactKm;
  if (exact && near[0]!.station.elevationM === elevationM) return near[0]!.station.normals;
  const chosen = near.slice(0, exact ? 1 : CLIMATE_MODEL.neighbours);
  const weights = chosen.map(({ km }) => (exact ? 1 : km ** -CLIMATE_MODEL.distancePower));
  const total = weights.reduce((sum, weight) => sum + weight, 0);
  const mean = (value: (station: Station) => number): number => chosen.reduce((sum, { station }, i) => sum + weights[i]! * value(station), 0) / total;
  const plain = (key: "precipitationMm" | "relativeHumidity" | "windMS" | "cloud"): Monthly => monthly((month) => mean((station) => station.normals[key][month]!));
  const temperature = (key: "minC" | "maxC"): Monthly =>
    monthly((month) => mean((station) => station.normals[key][month]! + CLIMATE_MODEL.lapseKPerM * (station.elevationM - elevationM) + zonalC(latitude, month) - zonalC(station.at[1], month)));
  return {
    minC: temperature("minC"),
    maxC: temperature("maxC"),
    precipitationMm: plain("precipitationMm"),
    relativeHumidity: plain("relativeHumidity"),
    windMS: plain("windMS"),
    cloud: plain("cloud"),
    extremeMinC: mean((station) => station.normals.extremeMinC + CLIMATE_MODEL.lapseKPerM * (station.elevationM - elevationM) + zonalColdC(latitude) - zonalColdC(station.at[1])),
  };
}

const KNOTS = MONTH_DAYS.reduce<number[]>((knots, days) => [...knots, knots[knots.length - 1]! + days], [0]);

function solve(matrix: number[][], right: number[]): number[] {
  const n = right.length;
  for (let k = 0; k < n; k++)
    for (let i = k + 1; i < n; i++) {
      const factor = matrix[i]![k]! / matrix[k]![k]!;
      if (factor === 0) continue;
      for (let j = k; j < n; j++) matrix[i]![j]! -= factor * matrix[k]![j]!;
      right[i]! -= factor * right[k]!;
    }
  const out = new Array<number>(n).fill(0);
  for (let i = n - 1; i >= 0; i--) {
    let sum = right[i]!;
    for (let j = i + 1; j < n; j++) sum -= matrix[i]![j]! * out[j]!;
    out[i] = sum / matrix[i]![i]!;
  }
  return out;
}

/** 〰️ Daily values of twelve monthly means: the differences of a periodic cubic spline through the cumulative sum, so every month keeps its mean and the year has no jump. */
export function annualCurve(means: Monthly): Float64Array {
  const mean = means.reduce((sum, value, month) => sum + value * MONTH_DAYS[month]!, 0) / 365;
  const y = [0];
  for (let month = 0; month < 12; month++) y.push(y[month]! + (means[month]! - mean) * MONTH_DAYS[month]!);
  const matrix = Array.from({ length: 12 }, () => new Array<number>(12).fill(0));
  const right = new Array<number>(12).fill(0);
  for (let i = 0; i < 12; i++) {
    const before = MONTH_DAYS[(i + 11) % 12]!;
    const after = MONTH_DAYS[i]!;
    matrix[i]![(i + 11) % 12] = before;
    matrix[i]![i] = 2 * (before + after);
    matrix[i]![(i + 1) % 12] = after;
    right[i] = 6 * ((y[i + 1]! - y[i]!) / after - (i === 0 ? y[12]! - y[11]! : y[i]! - y[i - 1]!) / before);
  }
  const second = solve(matrix, right);
  const out = new Float64Array(365);
  let previous = 0;
  for (let day = 1, month = 0; day <= 365; day++) {
    if (day > KNOTS[month + 1]!) month++;
    const h = MONTH_DAYS[month]!;
    const b = day - KNOTS[month]!;
    const a = h - b;
    const m0 = second[month]!;
    const m1 = second[(month + 1) % 12]!;
    const value = (m0 * a ** 3 + m1 * b ** 3) / (6 * h) + (y[month]! / h - (m0 * h) / 6) * a + (y[month + 1]! / h - (m1 * h) / 6) * b;
    out[day - 1] = value - previous + mean;
    previous = value;
  }
  return out;
}

/** 🌧️ Daily amounts of twelve monthly sums: a monotone periodic cubic through the cumulative sum, so every month keeps its sum and no day is negative. */
export function annualAmounts(sums: Monthly): Float64Array {
  const rate = sums.map((sum, month) => sum / MONTH_DAYS[month]!);
  const slope = rate.map((value, i) => {
    const before = rate[(i + 11) % 12]!;
    if (before <= 0 || value <= 0) return 0;
    const h0 = MONTH_DAYS[(i + 11) % 12]!;
    const h1 = MONTH_DAYS[i]!;
    return (3 * (h0 + h1)) / ((2 * h1 + h0) / before + (h1 + 2 * h0) / value);
  });
  const out = new Float64Array(365);
  for (let day = 0, month = 0; month < 12; month++) {
    const h = MONTH_DAYS[month]!;
    let previous = 0;
    for (let k = 1; k <= h; k++, day++) {
      const t = k / h;
      const value = sums[month]! * t * t * (3 - 2 * t) + h * slope[month]! * t * (1 - t) ** 2 - h * slope[(month + 1) % 12]! * t * t * (1 - t);
      out[day] = Math.max(0, value - previous);
      previous = value;
    }
  }
  return out;
}

/** ❄️ Lying snow in metres of every day from a cyclic degree-day balance. */
export function snowCover(meanC: ArrayLike<number>, rainMm: ArrayLike<number>): Float64Array {
  const out = new Float64Array(365);
  const { fallBelowC, meltMmPerK, densityKgM3, maxMm } = CLIMATE_MODEL.snow;
  let water = 0;
  for (let i = 0; i < 3 * 365; i++) {
    const day = i % 365;
    const mean = meanC[day]!;
    if (mean < fallBelowC) water = Math.min(maxMm, water + rainMm[day]!);
    if (mean > 0) water = Math.max(0, water - meltMmPerK * mean);
    out[day] = water / densityKgM3;
  }
  return out;
}

function sheltered(shelter: Shelter, day: DayClimate): DayClimate {
  if (shelter === "open") return day;
  if (shelter === "greenhouse") {
    const { floorC, sunK } = CLIMATE_MODEL.greenhouse;
    return { ...day, minC: Math.max(floorC, day.minC), meanC: Math.max(floorC, day.meanC + sunK), maxC: Math.max(floorC, day.maxC + sunK), rainMm: 0, windMS: 0, snowM: 0 };
  }
  const { coldC, warmC, spreadK, humidity } = CLIMATE_MODEL.room;
  const meanC = coldC + (warmC - coldC) * clamp(day.meanC / 30, 0, 1);
  return { ...day, minC: meanC - spreadK, meanC, maxC: meanC + spreadK, humidity: humidity[0] + (humidity[1] - humidity[0]) * day.humidity, rainMm: 0, windMS: 0, snowM: 0 };
}

/** 📍️ The day relevant to any daily observation, or undefined for a background year. */
export const weatherDay = (weather: Weather, day?: number): number | undefined => weather.rainMm !== undefined || weather.cloud !== undefined || weather.windMS !== undefined || weather.snowM !== undefined ? day : undefined;

/** 🗓️ The 365 days of a year of normals under a weather; index 0 is January 1st. Daily observations replace the selected day; its observed precipitation uses a snow balance starting from the preceding normal day. */
export function dailyClimate(normals: WeatherNormals, weather: Weather = NORMAL_WEATHER, selectedDay?: number): readonly DayClimate[] {
  const minC = annualCurve(normals.minC);
  const maxC = annualCurve(normals.maxC);
  const rain = annualAmounts(normals.precipitationMm);
  const cloud = annualCurve(normals.cloud);
  const humidity = annualCurve(normals.relativeHumidity);
  const wind = annualCurve(normals.windMS);
  const meanC = minC.map((low, day) => (low + maxC[day]!) / 2 + weather.anomalyK);
  const rainMm = rain.map((value) => value * weather.rainShare);
  const snow = snowCover(meanC, rainMm);
  const selected = selectedDay === undefined ? -1 : selectedDay - 1;
  if (selected >= 0 && selected < 365 && weather.rainMm !== undefined) {
    rainMm[selected] = weather.rainMm;
    if (weather.snowM === undefined) {
      const { fallBelowC, meltMmPerK, densityKgM3, maxMm } = CLIMATE_MODEL.snow;
      let water = snow[(selected + 364) % 365]! * densityKgM3;
      if (meanC[selected]! < fallBelowC) water = Math.min(maxMm, water + rainMm[selected]!);
      if (meanC[selected]! > 0) water = Math.max(0, water - meltMmPerK * meanC[selected]!);
      snow[selected] = water / densityKgM3;
    }
  }
  return Array.from({ length: 365 }, (_, day) =>
    sheltered(weather.shelter, {
      minC: minC[day]! + weather.anomalyK,
      meanC: meanC[day]!,
      maxC: maxC[day]! + weather.anomalyK,
      rainMm: rainMm[day]!,
      soilMm: weather.irrigated || weather.shelter !== "open" ? CLIMATE_MODEL.wateredMm : rainMm[day]!,
      cloud: (day === selected ? weather.cloud : undefined) ?? clamp(cloud[day]!, 0, 1),
      humidity: clamp(humidity[day]!, 0, 1),
      windMS: (day === selected ? weather.windMS : undefined) ?? Math.max(0, wind[day]!),
      snowM: (day === selected ? weather.snowM : undefined) ?? snow[day]!,
    }),
  );
}

/** ☀️ Solar declination in radians on a day of the year 1..365. */
export function declinationRad(day: number): number {
  const g = ((2 * Math.PI) / 365) * (day - 1);
  return 0.006918 - 0.399912 * Math.cos(g) + 0.070257 * Math.sin(g) - 0.006758 * Math.cos(2 * g) + 0.000907 * Math.sin(2 * g) - 0.002697 * Math.cos(3 * g) + 0.00148 * Math.sin(3 * g);
}

/** 🕰️ Hours between sunrise and sunset (upper limb, refracted). */
export function dayLengthHours(latitude: number, day: number): number {
  const phi = latitude * RAD;
  const delta = declinationRad(day);
  const cos = Math.cos(90.833 * RAD) / (Math.cos(phi) * Math.cos(delta)) - Math.tan(phi) * Math.tan(delta);
  return (2 * Math.acos(clamp(cos, -1, 1))) / RAD / 15;
}

/** 📐️ Altitude of the noon sun above the horizon in degrees. */
export function noonAltitudeDeg(latitude: number, day: number): number {
  return 90 - Math.abs(latitude - declinationRad(day) / RAD);
}

/** 🔆️ Clear-sky global irradiance on the ground in W/m² (Haurwitz 1945). */
export function clearSkyWM2(altitudeDeg: number): number {
  const sine = Math.sin(altitudeDeg * RAD);
  return sine <= 0 ? 0 : 1098 * sine * Math.exp(-0.057 / sine);
}

/** 🔦️ Irradiance of a clear sky on a surface normal to the sun in W/m² (Meinel and Meinel 1976), the upper bound of the beam. */
export function clearBeamWM2(altitudeDeg: number): number {
  const sine = Math.sin(altitudeDeg * RAD);
  return sine <= 0 ? 0 : 1361 * 0.7 ** ((1 / sine) ** 0.678);
}

/** 🌡️ Estimate local hourly temperature from the modeled daily temperature range. */
export function dayTemperatureAtHour(day: Pick<DayClimate, "minC" | "meanC" | "maxC">, hour: number): number {
  return day.meanC + Math.cos((hour - 15) * Math.PI / 12) * (day.maxC - day.minC) / 2;
}

/** 🏞️ Thermal environment at the selected hour or the standard noon reference. `solarWM2` combines the beam normal to the sun and the diffuse sky. */
export function environmentOf(conditions: Conditions, normals: WeatherNormals, exposure?: { readonly hour: number; readonly elevation: number }): Environment {
  const { place, day, weather } = conditions;
  const now = dailyClimate(normals, weather, day)[day - 1]!;
  const airTempC = exposure === undefined ? now.meanC + 0.75 * (now.maxC - now.meanC)
    : dayTemperatureAtHour(now, exposure.hour);
  const inside = weather.shelter === "room";
  const transmitted = weather.shelter === "open" ? 1 : inside ? 0.2 : 0.7;
  const altitude = exposure?.elevation ?? noonAltitudeDeg(place.latitude, day);
  const horizontalWM2 = transmitted * clearSkyWM2(altitude) * (1 - 0.75 * now.cloud ** 3.4);
  const diffuseWM2 = horizontalWM2 * clamp(0.15 + 0.85 * now.cloud ** 2, 0, 1);
  const beamWM2 = horizontalWM2 > 0 ? Math.min((horizontalWM2 - diffuseWM2) / Math.sin(altitude * RAD), transmitted * clearBeamWM2(altitude)) : 0;
  const solarWM2 = beamWM2 + diffuseWM2;
  const skyTempC = weather.shelter === "open" ? airTempC - 20 * (1 - now.cloud) - 1 : airTempC;
  const groundTempC = inside ? airTempC : now.snowM > 0 ? Math.min(0, airTempC) : airTempC + horizontalWM2 / 100;
  return {
    airTempC,
    meanRadiantTempC: inside ? airTempC : (skyTempC + groundTempC) / 2,
    skyTempC,
    groundTempC,
    relativeHumidity: now.humidity,
    windMS: now.windMS,
    windDirectionDeg: 0,
    solarWM2,
    diffuseFraction: solarWM2 > 0 ? diffuseWM2 / solarWM2 : 1,
    pressurePa: 101325 * (1 - 2.25577e-5 * place.elevationM) ** 5.25588,
  };
}
