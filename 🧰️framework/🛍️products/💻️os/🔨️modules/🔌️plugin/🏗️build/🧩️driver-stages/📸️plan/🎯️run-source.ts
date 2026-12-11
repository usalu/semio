/** 📸️ Selects component planning only when this source capture actually builds components. */
export function runSourceComponentPlanV1<T>(pluginIds: ReadonlySet<string>, cargo: readonly unknown[], plan: () => T): T | undefined {
  if (pluginIds.size) return plan();
  if (!cargo.length) throw Error("A component or Cargo source selection is required");
  return undefined;
}
