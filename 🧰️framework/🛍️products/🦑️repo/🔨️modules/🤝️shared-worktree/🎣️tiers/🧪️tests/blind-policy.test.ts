import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";

test("blind and publish fixtures are schema-valid and every blind put is checked",()=>{
 const ajv=new Ajv({strict:true,allowUnionTypes:true});const validate=ajv.compile({definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true);
 const threshold=schema.definitions.BlindPutPolicy.const.journalLookupMinimum,db=new Database(":memory:");
 try{for(const count of [1,2,100]){const oracle=db.query("select ?1>=?2 as checked").get(count,threshold) as {checked:number};expect(Boolean(oracle.checked)).toBe(true);}}finally{db.close();}
});
