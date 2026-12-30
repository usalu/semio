import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./prepared-bundle.json" with { type: "json" };
import { preparedLocalBundleProofV1 } from "../../📜️script.ts";

test("prepared browser proof requires the matching release Original and snapshot", () => {
  using db = new Database(":memory:");
  for (const row of fixture) {
    const oracle = db.query("select json_array_length(?1)=6 and json_extract(?1,'$[0]')='repo' and json_extract(?1,'$[1]')='dev' and json_extract(?1,'$[2]')='browser-build' and json_extract(?1,'$[3]')=?2 and json_extract(?1,'$[4]')='release' and json_extract(?1,'$[5]')='--local-bundle' and ?3 is not null as accepted").get(JSON.stringify(row.original), row.variant, row.snapshot) as { accepted: number };
    expect(Boolean(oracle.accepted)).toBe(row.expected);
    expect(preparedLocalBundleProofV1(row.original, row.variant, row.snapshot ?? undefined)).toBe(row.expected);
  }
});
