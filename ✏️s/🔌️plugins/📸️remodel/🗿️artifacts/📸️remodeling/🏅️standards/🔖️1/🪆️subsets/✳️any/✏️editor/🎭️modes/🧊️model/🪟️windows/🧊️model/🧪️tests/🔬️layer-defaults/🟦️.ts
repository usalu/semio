/** 🧪️ lodash (third-party) resolves the same shown layers from the choices and the result-mesh defaults, and ajv admits those choices as layer settings. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import defaults from "lodash/defaults";
import table from "../🧫️fixtures/👓️layer-defaults/🔣️.json";
import schema from "../../🎚️config/🧬️schema/🔣️.json";

const admits = new Ajv({ strict: false }).compile(schema.$defs.RemodelingLayerVisibility);

test("an unchosen evidence layer is shown exactly while there is no result mesh", () => {
  for (const { mesh, choices, shown } of table.cases) {
    expect(admits({ mesh: true, gcps: true, motion: true, ...choices })).toBe(true);
    expect(defaults({ ...choices }, { dense: !mesh, sparse: !mesh, cameras: !mesh })).toEqual(shown);
  }
});
