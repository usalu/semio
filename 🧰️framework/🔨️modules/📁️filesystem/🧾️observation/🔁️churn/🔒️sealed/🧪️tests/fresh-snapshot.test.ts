import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { concurrentEditV1 } from "../../🟦️.ts";
import { freshSnapshotEditV1, runSealedPhaseV1, sealedPhaseV1 } from "../🟦️.ts";
import cases from "./fresh-snapshot.json";

for (const row of cases) {
  test(row.name, async () => {
    const cause = row.fresh
      ? freshSnapshotEditV1("bytes", "Cargo.lock", "checksum changed")
      : concurrentEditV1("bytes", "Cargo.lock", "checksum changed", "build");
    const failure = row.wrapped ? Error("wrapped input change", { cause }) : cause;
    let runs = 0;
    let refused = false;
    try {
      await runSealedPhaseV1(async attempt => {
        runs++;
        if (attempt === 0) throw failure;
      }, { environment: { SEMIO_LANGUAGE: "en" }, report() {} });
    } catch (error) {
      expect(error).toBe(failure);
      expect(sealedPhaseV1(error)).toBe(false);
      refused = true;
    }
    using db = new Database(":memory:");
    const expected = db.query("select case when ?1 then 1 else 2 end as runs, ?1 as refused").get(Number(row.fresh));
    expect({ runs, refused: Number(refused) }).toEqual(expected);
  });
}
