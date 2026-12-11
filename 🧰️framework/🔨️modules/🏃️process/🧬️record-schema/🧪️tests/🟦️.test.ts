import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../🏗️build/🌡️host-capacity/🧬️schema/🔣️.json" with {type:"json"};

test("the native tree scope pattern agrees with the declared schema and neutral cases",()=>{
 const rule=schema.definitions.ObservedTree.properties.scope,check=new Ajv().compile(rule),source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8");
 expect(rule.pattern).toBe(fixture.pattern);
 expect(source).toContain('"^[a-f0-9]{64}$" => bytes.len() == 64 && bytes.iter().all(|byte| matches!(byte, b\'0\'..=b\'9\' | b\'a\'..=b\'f\'))');
 for(const row of fixture.cases)expect(check(row.value)).toBe(row.valid);
});
