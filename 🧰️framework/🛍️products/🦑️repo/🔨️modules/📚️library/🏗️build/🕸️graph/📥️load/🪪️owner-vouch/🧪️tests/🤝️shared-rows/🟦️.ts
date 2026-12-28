/** 🤝️ Contract: the owners of one read over a frozen source prove a shared path row once; a row with another fact, a row of an installed package or behind a link, and every row of a live tree are probed. Cases `./🔣️.json`, oracle `./🐍️.py`.
 * @see ../../🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,rmSync,statSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {spawnSync} from "node:child_process";
import {immutableJournalFeedV1,openOwnerVouchV1,vouchedOwnerV1} from "../../🟦️.ts";
import type {JournalRowV1} from "../../../🗞️journal-clean/🟦️.ts";
import fixture from "./🔣️.json";

const holds=(row:JournalRowV1):boolean=>row.kind==="exists"?existsSync(row.path)===row.fact:(statSync(row.path).isDirectory()?"directory":"file")===row.fact;

test("shared proofs of a frozen source, equal to an independent model",async()=>{
  const root=mkdtempSync(join(tmpdir(),"shared-rows-")),ledger=mkdtempSync(join(tmpdir(),"shared-ledger-")),results:{probed:number[];held:boolean[]}[]=[];
  try{
    for(const path of fixture.tree.directories)mkdirSync(join(root,path),{recursive:true});
    for(const path of fixture.tree.files)writeFileSync(join(root,path),"");
    for(const [link,target] of fixture.tree.links)symlinkSync(join(root,target!),join(root,link!),"junction");
    for(const [index,row] of fixture.cases.entries()){
      const frozen=immutableJournalFeedV1("lane-"+index),feed=row.frozen?frozen:{excluder:frozen.excluder,cursor:frozen.cursor,since:frozen.since};
      const vouch=await openOwnerVouchV1({feed,root,file:join(ledger,index+".vouched.json"),key:"format",insensitive:false}),probed:number[]=[],held:boolean[]=[];
      for(const owner of row.owners){
        const rows=fixture.rows[owner.replace(/2$/u,"") as keyof typeof fixture.rows].map(([kind,path,fact])=>({kind:kind as string,path:join(root,path as string).replaceAll("\\","/"),fact}));
        let count=0;
        held.push(await vouchedOwnerV1(vouch,owner,async(all,clean)=>{const asked=all.filter(item=>clean?.(item)!==true);count=asked.length;return asked.every(holds);}).hold(rows));
        probed.push(count);
      }
      results.push({probed,held});
      expect({probed,held},row.name).toEqual({probed:row.probed,held:row.held});
    }
    const model=spawnSync("python3",["-I",join(dirname(fileURLToPath(import.meta.url)),"🐍️.py")],{input:JSON.stringify(fixture)});
    expect(model.stderr.toString()).toBe("");
    expect(JSON.parse(model.stdout.toString())).toEqual(results);
    expect(lstatSync(join(root,"pkg/link")).isSymbolicLink()).toBe(true);
  }finally{rmSync(root,{recursive:true,force:true});rmSync(ledger,{recursive:true,force:true});}
});
