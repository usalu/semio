import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,mkdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import rows from "./lost-parent.json" with {type:"json"};
import ledger from "../../🧬️schema/ledger.json" with {type:"json"};

/** 🕳️ Independent reference of the lost parent rule of the native growth client over a real grant directory.
 * @see ../🦀️.rs */
test("a failed worker is retried only while its parent grant may still be in the ledger",()=>{
 for(const row of rows){
  const directory=mkdtempSync(join(tmpdir(),"growth-lost-"));
  try{
   mkdirSync(join(directory,ledger.const.grantsDirectory));
   const path=row.parent===null?undefined:join(directory,ledger.const.grantsDirectory,row.parent+".json");
   if(path!==undefined&&row.row==="present")writeFileSync(path,"{}");
   expect({name:row.name,retried:path===undefined||existsSync(path)}).toEqual({name:row.name,retried:row.retried});
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
});
