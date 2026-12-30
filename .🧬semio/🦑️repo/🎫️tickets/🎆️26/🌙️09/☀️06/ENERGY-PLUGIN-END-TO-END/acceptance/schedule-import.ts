/** 🗓️ The mounted neutral cases specify the retained schedule and gain identity. */
export type ScheduleCase = {name: string; document: unknown; constantIds: number[]; lightScheduleIds: number[]};
export function exactScheduleImport(value: unknown, fixture: ScheduleCase): boolean {
  const model = (value as {model?: {zones?: {id: number}[]; schedules?: {constants?: {id: number; value: number}[]}; lighting?: {zone_id: number; schedule_id: number; watts_per_area: number}[]}} | null)?.model;
  if (!model || !Array.isArray(model.zones) || !Array.isArray(model.schedules?.constants) || !Array.isArray(model.lighting)) return false;
  const schedules = model.schedules.constants, lights = model.lighting;
  return JSON.stringify(schedules.map(row => row.id).sort((a,b) => a-b)) === JSON.stringify(fixture.constantIds)
    && schedules.length === 1 && schedules[0]?.id === 0 && schedules[0]?.value === 0.75
    && JSON.stringify(lights.map(row => row.schedule_id).sort((a,b) => a-b)) === JSON.stringify(fixture.lightScheduleIds)
    && lights.length === 1 && lights[0]?.watts_per_area === 8 && model.zones.some(row => row.id === lights[0]?.zone_id);
}
