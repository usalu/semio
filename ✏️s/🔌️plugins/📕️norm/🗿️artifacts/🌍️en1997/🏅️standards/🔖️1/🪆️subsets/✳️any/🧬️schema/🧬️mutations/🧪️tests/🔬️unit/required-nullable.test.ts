/** 🕳️ Checks with Ajv that a nullable member of a mutation payload may be null but never missing; `./🦀️.rs` holds the Rust decoders to the same vectors. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import vectors from "./required-nullable.json" with { type: "json" };
import caseNumber from "../../🔢️change-case-number/🧬️schema/🔣️.json" with { type: "json" };
import caseText from "../../🔤️change-case-text/🧬️schema/🔣️.json" with { type: "json" };
import snapshot from "../../../📸️snapshot/🔣️.json" with { type: "json" };
import precautions from "../../🏛️change-load-case-precautions/🧬️schema/🔣️.json" with { type: "json" };

const schemas: Record<string, object> = { "change-case-number": caseNumber, "change-case-text": caseText, "change-load-case-precautions": precautions };

test("nullable mutation members are required", () => {
  const ajv = new Ajv({ strict: false });
  ajv.addSchema(snapshot);
  for (const vector of vectors) expect([vector.name, ajv.validate(schemas[vector.leaf]!, vector.payload)]).toEqual([vector.name, vector.valid]);
});
