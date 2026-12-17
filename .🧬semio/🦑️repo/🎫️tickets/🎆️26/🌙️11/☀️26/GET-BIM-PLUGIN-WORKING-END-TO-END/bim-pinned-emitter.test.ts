import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { descriptorEmitterPreparedSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/📋️contract/🟦️.ts";
import { rootDevPlaygroundRequestV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts";

test("BIM retained emitter requires a cut and its prepared compiler selection", () => {
  const pin = ["a", "b", "c"].map(x => x.repeat(64)).join(":"), base = ["dev", "playground", "bim", "react", "prototype", "--published-emitter", pin];
  const db = new Database(":memory:");
  try {
    for (const digest of ["", "d".repeat(64)]) {
      const accepted = rootDevPlaygroundRequestV1([...base, `--source-cut${digest ? `=${digest}` : ""}`]) !== null;
      const oracle = db.query("select length(?) = 64 as accepted").get(digest) as { accepted: number };
      expect(accepted).toBe(Boolean(oracle.accepted));
    }
    expect(descriptorEmitterPreparedSelectionV1("prototype", false, "bim")?.packages).toEqual(["semio-plugin-describe"]);
    expect(descriptorEmitterPreparedSelectionV1("prototype", true, "bim")).toBeUndefined();
  } finally { db.close(); }
});
