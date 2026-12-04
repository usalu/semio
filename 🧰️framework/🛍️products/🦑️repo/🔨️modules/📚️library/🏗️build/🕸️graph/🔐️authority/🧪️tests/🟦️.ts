import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {buildGraphProducerAuthorityV1} from "../🟦️.ts";
import {decodeAuthorityObservationsV1} from "../../../👁️observation/🔢️row-table/🟨️.mjs";
import schema from "../../../🧬️schema/📥️authority.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const Ajv = createRequire(process.cwd() + "/package.json")("ajv").default;
const accepts = new Ajv({strict:false}).compile(schema);
const digest = createHash("sha256").update("{}").digest("hex");
const module = {implementation:digest,publication:digest};

test("graph receipt references agree with the producer reader and Ajv", () => {
 for (const row of fixture.rows) {
  const receipt = {version:4,module,membership:digest,graph:digest,observations:row.observations};
  expect(buildGraphProducerAuthorityV1(receipt,module), row.id).toBe(accepts(receipt));
  const accepted = () => decodeAuthorityObservationsV1(row.observations,schema.definitions.ObservationKind.enum);
  if (row.valid) expect(accepted, row.id).not.toThrow();
  else expect(accepted, row.id).toThrow("Closed indexed authority observations required");
 }
});
