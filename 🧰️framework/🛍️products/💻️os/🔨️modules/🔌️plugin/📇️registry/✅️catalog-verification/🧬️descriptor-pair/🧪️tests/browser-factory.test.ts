import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {verifyBrowserFactoryDescriptorV1} from "../🟦️.ts";
import fixture from "./browser-factory.json" with {type:"json"};
test("browser factory descriptor binds model pack and JSON",()=>{const base="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/",json=readFileSync(base+"🔣️.json"),pack=readFileSync(base+"🛂️.descriptor.semio"),db=new Database(":memory:");try{for(const row of fixture.cases){const expected=!!(db.query("select ?1='exact' and ?2='exact'").values(row.json,row.pack)[0] as unknown[])[0];let accepted=true;try{verifyBrowserFactoryDescriptorV1(row.json==="exact"?json:Buffer.from("{}"),pack,row.pack==="exact"?pack:Buffer.from("broken"));}catch{accepted=false;}expect(accepted,row.id).toBe(expected);expect(expected).toBe(row.accepted);}}finally{db.close();}});
