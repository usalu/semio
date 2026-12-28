/** 🌬️ The air a reader chose for a thermal figure, as one value: the reference environment preset, the environment values set by hand, the flow layers, the conditions of the flow and the detail of its marks. The viewer, every pane of the comparison and the playgrounds hold exactly this and write it with the same address names, so one set of controls and one codec serves them all.
 *
 * Only what differs from the default is written: {@link airToParams} writes `env` (the preset), the environment quantities, `wp=log` with the flow quantities, the mark quantities and `fl` (the layers); {@link airFromParams} reads them back and ignores what is unknown or out of range. A pane of the comparison carries the same as one token ({@link airToken}, `name:value` pairs joined by `;`).
 *
 * @see ../../🌤️environments/🟦️.ts — the quantities and their address names
 * @see ../🎚️settings/🟦️.ts — the defaults of the conditions and of the mark detail
 */
import type { Asset, Environment, FlowConditions, FlowLayer, FlowMarkDetail, Slug } from "@teaching/staffage";
import { ENVIRONMENT_QUANTITIES, environmentOf, isPreset, readQuantities, writeQuantities, type EnvironmentOverride } from "../../🌤️environments/🟦️.ts";
import { FLOW_DEFAULTS, FLOW_QUANTITIES, MARK_DEFAULTS, MARK_QUANTITIES, SHOWN_FLOW_LAYERS, flowConditionsOf, flowLayersCode, flowLayersFrom, type FlowSettings } from "../🎚️settings/🟦️.ts";

/** 🌬️ The air without its layers: what the air controls read and change. */
export type AirState = { readonly preset: Slug | null; readonly environment: EnvironmentOverride; readonly flowSettings: FlowSettings; readonly flowDetail: FlowMarkDetail };

/** 🌊️ The air with the layers of the flow view. */
export type AirView = AirState & { readonly flow: readonly FlowLayer[] };

/** 🌱️ The air nobody changed: the asset's own environment, the default layers, conditions and mark detail. */
export const DEFAULT_AIR: AirView = { preset: null, environment: {}, flow: SHOWN_FLOW_LAYERS, flowSettings: {}, flowDetail: {} };

const offDefault = <K extends string>(values: Partial<Record<K, number>>, defaults: Readonly<Record<K, number>>): Partial<Record<K, number>> => Object.fromEntries(Object.entries(values).filter(([key, value]) => value !== defaults[key as K])) as Partial<Record<K, number>>;

/** 📥️ The air a source names (`get` reads one name, an address query or the pairs of a token). */
export function airFromParams(get: (name: string) => string | null): AirView {
  const preset = get("env");
  return {
    preset: isPreset(preset) ? preset : null,
    environment: readQuantities(ENVIRONMENT_QUANTITIES, get, "param"),
    flow: flowLayersFrom(get("fl")),
    flowSettings: { ...offDefault(readQuantities(FLOW_QUANTITIES, get, "param"), FLOW_DEFAULTS), ...(get("wp") === "log" ? { profile: "logarithmic" as const } : {}) },
    flowDetail: offDefault(readQuantities(MARK_QUANTITIES, get, "param"), MARK_DEFAULTS),
  };
}

/** 📤️ Writes the air that differs from the default to a sink, in a stable order. */
export function airToParams(air: AirView, set: (name: string, value: string) => void): void {
  const layers = flowLayersCode(air.flow);
  if (layers !== null) set("fl", layers);
  if (air.preset !== null) set("env", air.preset);
  writeQuantities(ENVIRONMENT_QUANTITIES, air.environment, set);
  const { profile, ...settings } = air.flowSettings;
  if (profile === "logarithmic") set("wp", "log");
  writeQuantities(FLOW_QUANTITIES, settings, set);
  writeQuantities(MARK_QUANTITIES, air.flowDetail, set);
}

/** 🔤️ The air as one token (`""` for the default air). */
export function airToken(air: AirView): string {
  const pairs: string[] = [];
  airToParams(air, (name, value) => pairs.push(`${name}:${value}`));
  return pairs.join(";");
}

/** 🔍️ The air of a token. */
export function airFromToken(token: string | undefined): AirView {
  const pairs = new Map((token ?? "").split(";").flatMap((pair): [string, string][] => {
    const at = pair.indexOf(":");
    return at > 0 ? [[pair.slice(0, at), pair.slice(at + 1)]] : [];
  }));
  return airFromParams((name) => pairs.get(name) ?? null);
}

/** 🟰️ Whether the air is the default air. */
export const isDefaultAir = (air: AirView): boolean => airToken(air) === "";

/** 🧮️ What a figure, a 3D stage or a placement takes of the air: the environment it is solved in (absent while it is the asset's own), the layers, the conditions of the solve and the mark detail. */
export type FigureAir = { readonly environment?: Environment; readonly flow: readonly FlowLayer[]; readonly flowConditions: FlowConditions; readonly flowDetail: FlowMarkDetail };

/** 🧮️ The props of the air of `asset`: the same rule the viewer follows, so every surface that shows a flow solves it under the same air. */
export function figureAir(asset: Asset, air: AirView): FigureAir {
  const { environment, own } = environmentOf(asset, air.preset, air.environment);
  return { ...(own ? {} : { environment }), flow: air.flow, flowConditions: flowConditionsOf(air.flowSettings), flowDetail: air.flowDetail };
}
