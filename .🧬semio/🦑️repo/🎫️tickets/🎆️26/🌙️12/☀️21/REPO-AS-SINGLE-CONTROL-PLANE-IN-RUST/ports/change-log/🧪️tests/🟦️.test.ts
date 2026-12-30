import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

const ajv=new Ajv2020({strict:true}).addSchema(schema,"log");

test("the policy and every line a case implies are admitted by the schema",()=>{
 expect(ajv.validate("log#/definitions/Policy",policy)).toBe(true);
 for(const row of cases.rows)for(const [path,rescan] of row.rows)expect(ajv.validate("log#/definitions/Line",{path,rescan})).toBe(true);
});

/** 🔮️ A second reading of the row rule. */
test.each(cases.rows)("rows: $name",({paths,rows})=>{
 const found=new Map<string,boolean>();
 for(const raw of paths){
  if(raw.startsWith(policy.directory+"/"))continue;
  const rescan=raw.endsWith("/"),parts=raw.replace(/\/+$/u,"").split("/");
  if(!rescan&&parts.slice(0,-1).some(part=>policy.coalesced.includes(part)))parts.pop();
  const path=parts.join("/");
  found.set(path,(found.get(path)??false)||rescan);
 }
 expect([...found].sort(([left],[right])=>left<right?-1:1)).toEqual(rows as [string,boolean][]);
});
