import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtemp, mkdir, writeFile, rm, symlink, realpath} from "node:fs/promises";
import {join} from "node:path";
import cases from "./acceptance-input-cases.json" with {type:"json"};
import {verifyAcceptanceInputsV1} from "./acceptance-input.mjs";

test("bounded input verification matches independent byte equality",async()=>{
 const base=await realpath(await mkdtemp(join(import.meta.dir,"🗑️generated","pdf-input-"))),source=join(base,"source"),copy=join(base,"copy"),db=new Database(":memory:");
 try {await mkdir(source);await mkdir(copy);for(const row of cases){await writeFile(join(source,"x.py"),row.source);await writeFile(join(copy,"x.py"),row.copy);const expected=Boolean((db.query("select ?1 = ?2 ok").get(row.source,row.copy) as {ok:number}).ok);expect(expected).toBe(row.accepted);let accepted=true;try{await verifyAcceptanceInputsV1(source,copy,["x.py"])}catch{accepted=false}expect(accepted).toBe(expected);}for(const names of [[],["../x.py"],["x.py","x.py"],["🗑️generated"],["X.py","x.py"]]) await expect(verifyAcceptanceInputsV1(source,copy,names)).rejects.toThrow();await writeFile(join(copy,"extra"),"extra");await expect(verifyAcceptanceInputsV1(source,copy,["x.py"])).rejects.toThrow();await rm(join(copy,"extra"));await rm(join(copy,"x.py"));await mkdir(join(copy,"x.py"));await expect(verifyAcceptanceInputsV1(source,copy,["x.py"])).rejects.toThrow();await rm(join(copy,"x.py"),{recursive:true});try{await symlink(join(source,"x.py"),join(copy,"x.py"));await expect(verifyAcceptanceInputsV1(source,copy,["x.py"])).rejects.toThrow();}catch(error){if(!["EPERM","EACCES","ENOTSUP"].includes((error as NodeJS.ErrnoException).code??""))throw error;}}finally{db.close();await rm(base,{recursive:true,force:true});}
});
