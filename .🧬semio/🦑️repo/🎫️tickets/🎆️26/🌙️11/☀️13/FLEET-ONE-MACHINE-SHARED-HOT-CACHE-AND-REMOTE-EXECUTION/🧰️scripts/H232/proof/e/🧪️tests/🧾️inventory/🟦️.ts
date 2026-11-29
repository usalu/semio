/** 🧾️ Every actual generated command family admits its authored execution service: the inventory is prepared once beneath the genuine target-execution birth and received unchanged. */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import {targetExecutionAdmissionV1} from "../../🧾️admission/🟦️.ts";
test("every actual generated command family admits its authored execution service through the independent schema",async()=>{
 const {cacheInternals}=await import("../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs"),validate=new Ajv({strict:true,allErrors:true}).compile(schema),path=process.env.SEMIO_TARGET_EXECUTION_INVENTORY_FILE,digest=process.env.SEMIO_TARGET_EXECUTION_INVENTORY_SHA256;
 if(!path||!digest)throw Error("Original prepared execution inventory required");
 const bytes=readFileSync(path),capture=JSON.parse(bytes.toString());expect(createHash("sha256").update(bytes).digest("hex")).toBe(digest);expect(capture.original).toEqual(capture.received);expect(capture.value.producer).toMatch(/^[a-f0-9]{64}$/);
 const {admitted,empty,refused}=targetExecutionAdmissionV1(capture.value.groups,declaration=>validate(declaration) as boolean,target=>cacheInternals.targetExecutionKindV1(target));
 expect(empty,"families without a target").toEqual([]);expect(refused,"targets refused").toEqual([]);expect(admitted).toBeGreaterThan(0);
});
