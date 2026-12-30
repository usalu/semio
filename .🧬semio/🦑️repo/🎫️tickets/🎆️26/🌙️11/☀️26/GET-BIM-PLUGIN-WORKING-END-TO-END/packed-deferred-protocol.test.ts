import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { isPackedDeferredLoadEvent, isPackedDeferredLoadCommand } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/📨️protocol/🟦️.ts";
import vectors from "./packed-deferred-protocol.vectors.json";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🧬️schema/🔣️.json";
test("deferred event guard agrees with independent JSON schema validation",async()=>{const {default:Ajv}=await import("ajv");const validate=new Ajv({strict:false}).addSchema(schema).getSchema(schema.$id+"#/$defs/PackedDeferredLoadEvent")!;for(const row of vectors.cases){expect(isPackedDeferredLoadEvent(row.value),row.name).toBe(row.valid);expect(validate(row.value),row.name).toBe(row.valid);}});

test("self-contained command validator agrees with independent schema",async()=>{const {default:Ajv}=await import("ajv");const validate=new Ajv({strict:false}).addSchema(schema).getSchema(schema.$id+"#/$defs/PackedDeferredLoadCommand")!;const serial=new Function("return ("+isPackedDeferredLoadCommand.toString()+")")();for(const row of vectors.commands){expect(serial(row.value),row.name).toBe(row.valid);expect(validate(row.value),row.name).toBe(row.valid);}});
