import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {readExecInputManifestV1} from "../🟦️.ts";

test("exec input rosters are finite, unique, sibling-only and contain the selected script",()=>{
 const ajv=new Ajv({strict:false}),db=new Database(":memory:");try{for(const row of cases){const document={version:1,files:row.files},shape=ajv.validate(schema,document),names=JSON.stringify(row.files.map(file=>file.name)),oracle=db.query("select count(*)=count(distinct lower(value)) and sum(value=?2)=1 and sum(instr(value,char(34)))=0 as valid from json_each(?1)").get(names,row.script) as {valid:number};let actual=true;try{readExecInputManifestV1(document,row.script);}catch{actual=false;}expect(actual).toBe(row.valid);expect(Boolean(shape)&&Boolean(oracle.valid)).toBe(row.valid);}}finally{db.close();}
});
