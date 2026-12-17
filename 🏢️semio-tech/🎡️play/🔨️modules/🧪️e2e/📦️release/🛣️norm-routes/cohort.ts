export const isNormComponent = (id: string): boolean => id === "norm" || id.startsWith("norm-");

/** 🧾️ Requires one published module for every Norm component in the authored standards scope. */
export function requirePublishedNormComponentsV1(moduleIds: readonly string[], standardsComponents: readonly string[]): void {
  const expected = standardsComponents.filter(isNormComponent).sort();
  const actual = moduleIds.filter(isNormComponent).sort();
  if (expected.length === 0 || expected.length !== actual.length || expected.some((id, index) => id !== actual[index])) {
    throw new Error([
      `Published Norm modules must match the standards scope. Expected [${expected.join(", ")}], found [${actual.join(", ")}]`,
      `Die veröffentlichten Norm-Module müssen dem Normenbereich entsprechen. Erwartet [${expected.join(", ")}], gefunden [${actual.join(", ")}]`,
    ].join(" / "));
  }
}
