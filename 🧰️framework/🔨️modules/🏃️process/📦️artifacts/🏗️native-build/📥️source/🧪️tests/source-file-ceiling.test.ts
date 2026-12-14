import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./source-file-ceiling.json" with {type:"json"};
import schema from "../🎟️admission/🧬️schema/🔣️.json" with {type:"json"};
import {rustSourceFileCeilingV1} from "../🟦️.ts";

test("source file ceiling preserves the admitted source boundary",()=>{const validate=new Ajv().compile(schema.properties.maxSourceBytes),db=new Database(":memory:");try{for(const row of fixture.cases){const oracle=db.query("select typeof(?1) in ('integer','real') and ?1 >= 1 and ?1 <= 9007199254740991 and ?1 = cast(?1 as integer) as accepted").get(row.value) as {accepted:number};const expected=Boolean(oracle.accepted)&&Boolean(validate(row.value));expect(expected).toBe(row.accepted);if(expected)expect(rustSourceFileCeilingV1(row.value as number) as unknown).toBe(row.value);else expect(()=>rustSourceFileCeilingV1(row.value as number)).toThrow();}}finally{db.close();}});
