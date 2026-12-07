import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,writeFileSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {cargoSelectedWorkspaceLockV1,requireAdmittedCargoSelectionV1} from "../../🟦️.ts";
import {CurrentPhysicalOwnerV1} from "../../../../../../../📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import schema from "../🧬️schema/🔣️.json";
import cases from "./🔣️.json";

test("selected lock remains strict while unrelated live ancestor changes",async()=>{const valid=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),sink=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated");mkdirSync(sink,{recursive:true});try{for(const row of cases){expect(valid(row)).toBe(true);expect(db.query("SELECT ? = 'live' AS accepted").get(row.changed)).toEqual({accepted:Number(row.accepted)});const root=mkdtempSync(join(sink,"selected-lock-")),cut=join(root,"cut"),live=join(root,"Cargo.lock"),lock=cargoSelectedWorkspaceLockV1(cut);try{mkdirSync(cut);writeFileSync(live,"live 1");writeFileSync(lock,"cut 1");const control={maxBytes:1024,maxWork:100,chunkBytes:1024,cancelled:()=>false,remainingMs:()=>10000,onProgress:()=>{}};const owner=new CurrentPhysicalOwnerV1(cut,control);await owner.digest(lock);writeFileSync(row.changed==="live"?live:lock,"changed");if(row.accepted)await owner.recheck();else await expect(owner.recheck()).rejects.toThrow("changed before transfer");}finally{rmSync(root,{recursive:true,force:true});}}}finally{db.close();}});

test("fabricated workspace selection cannot transfer authority",()=>{const fake={cargoWorkspace:"/tmp",startedMs:0,inputs:[]};expect(()=>requireAdmittedCargoSelectionV1(fake,"/tmp","/tmp/Cargo.toml",{} as never)).toThrow("Actual admitted Cargo selection");});
