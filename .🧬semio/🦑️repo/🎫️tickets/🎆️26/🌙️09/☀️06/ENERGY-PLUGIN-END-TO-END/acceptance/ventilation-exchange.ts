/** 🌬️ Compares the authored ventilation identity, values and daily schedule across snapshots. */
import {isDeepStrictEqual} from "node:util";
export function ventilationData(snapshot: any): unknown {
  const model = snapshot?.model;
  if (!Array.isArray(model?.mechanical_ventilations) || model.mechanical_ventilations.length !== 1) return null;
  const vent = model.mechanical_ventilations[0], zone = model.zones?.find((row:any) => row.id === vent.zone_id), daily = model.schedules?.daily?.filter((row:any) => row.id === vent.schedule_id);
  if (!zone || daily?.length !== 1 || !Array.isArray(daily[0].hourly_values) || daily[0].hourly_values.length !== 24) return null;
  return {id:vent.id,zone_id:vent.zone_id,zone_name:zone.name,schedule_id:vent.schedule_id,design_flow_m3_s:vent.design_flow_m3_s,fan_delta_pressure_pa:vent.fan_delta_pressure_pa,fan_total_efficiency:vent.fan_total_efficiency,schedule:daily[0].hourly_values,interpolation:daily[0].interpolation,limits:daily[0].limits ?? null};
}
export function preservesVentilation(expected: unknown, actual: unknown): boolean {
  const left=ventilationData(expected), right=ventilationData(actual);
  return left !== null && right !== null && isDeepStrictEqual(left,right);
}
