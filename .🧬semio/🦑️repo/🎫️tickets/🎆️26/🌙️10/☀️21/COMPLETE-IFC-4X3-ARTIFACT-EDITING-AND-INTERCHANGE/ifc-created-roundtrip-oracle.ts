/** 🧾 Narrow independent parser observations, not actor or export authority. */
export type CreatedWallObservationV1 = Readonly<{ schema: string; expressId: number; globalId: string; type: string; matches: number }>;
export type CreatedWallExpectedV1 = Readonly<{ schema: "IFC4X3_ADD2"; expressId: number; globalId: string }>;

/** 🧱 Requires the same unique parsed wall identity after a real reopen. */
export function requireCreatedWallReadbackV1(expected: CreatedWallExpectedV1, source: CreatedWallObservationV1, reopened: CreatedWallObservationV1): void {
  if (expected.schema !== "IFC4X3_ADD2" || !Number.isSafeInteger(expected.expressId) || expected.expressId < 1 || expected.expressId > 4294967295 || !/^[0-3][0-9A-Za-z_$]{21}$/u.test(expected.globalId)) throw Error("created-wall.expected");
  for (const row of [source, reopened]) {
    if (row.schema !== expected.schema || row.expressId !== expected.expressId || row.globalId !== expected.globalId || row.type !== "IFCWALL" || row.matches !== 1) throw Error("created-wall.identity");
  }
}
