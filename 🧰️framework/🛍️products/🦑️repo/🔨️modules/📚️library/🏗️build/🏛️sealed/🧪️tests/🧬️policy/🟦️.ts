import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {moduleNewestChangeV1,schemaRowsOfSnapshotV1} from "../../📤️promotion/🟦️.ts";

test("promotion policy declares companion directories, bounded capture rounds and schema refusal in both languages",()=>{
 const validate=new Ajv({strict:false}).compile(schema);expect(validate(policy),JSON.stringify(validate.errors)).toBe(true);
 expect(policy.moduleCompanions).toContain("🧬️schema");expect(policy.moduleCompanions).toContain("📖️texts");expect(policy.captureRounds).toBeGreaterThanOrEqual(policy.captureAttempts);expect(policy.texts.recapturing.de).toContain("{round}");
 expect(policy.texts.schemaUnresolved.en).toContain("{reference}");expect(policy.texts.schemaUnresolved.de).toContain("{reference}");
 expect(moduleNewestChangeV1(import.meta.dir,[]).atMs).toBe(0);
 const encode=(path:string,text:string)=>({path,base64:Buffer.from(text).toString("base64")});
 const rows=schemaRowsOfSnapshotV1([encode("a.ts",'import schema from "./schema.json"; schema.definitions.Missing.const;'),encode("schema.json",'{"definitions":{}}')]);expect(rows).toHaveLength(1);expect(rows[0]!.message).toContain("schema.definitions.Missing.const");
});
