import {describe,expect,test} from "bun:test";
import {chmod,mkdir,mkdtemp,rm,symlink,writeFile} from "node:fs/promises";
import {existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {unlinkOwnedLeafV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Case=(typeof fixture.cases)[number];

/** 🌱️ Creates the leaf a case names inside a fresh directory and returns its path. */
async function plant(root:string,item:Case):Promise<string>{
 const path=join(root,"leaf");
 if(item.leaf==="file"){await writeFile(path,"x");await chmod(path,item.mode);}
 if(item.leaf==="symlink"){await writeFile(join(root,"target"),"x");await symlink(join(root,"target"),path);}
 if(item.leaf==="directory")await mkdir(path,{mode:item.mode});
 return path;
}

describe("🚮️ unlinkOwnedLeafV1",()=>{
 for(const item of fixture.cases){
  test(item.name,async()=>{
   const root=await mkdtemp(join(tmpdir(),"unlink-"));
   try{
    const path=await plant(root,item);
    if("error" in item){await expect(unlinkOwnedLeafV1(path)).rejects.toMatchObject({code:item.error});return;}
    expect(await unlinkOwnedLeafV1(path)).toBe(item.removed);
    expect(existsSync(path)).toBe(false);
    const reference=await plant(root,item);
    await rm(reference,{force:true});
    expect(existsSync(reference)).toBe(false);
   }finally{await rm(root,{recursive:true,force:true});}
  });
 }
});
