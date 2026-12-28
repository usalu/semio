import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {keepPendingRestoresV1,pendingRestoresV1} from "../🟦️.ts";
import vectors from "../../⚙️engine/🧪️tests/🧫️fixtures/🩹️pending-restores.json";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test.each(vectors.cases)("$name",row=>{
 const tree=mkdtempSync(join(tmpdir(),"restores-")),file=join(tree,"r.txt");scratch.push(tree);
 writeFileSync(file,vectors.held);
 keepPendingRestoresV1(tree,["r.txt"]);
 if(row.atStart===null)rmSync(file);else writeFileSync(file,row.atStart);
 expect(pendingRestoresV1(tree)).toEqual(row.rearmed?["r.txt"]:[]);
});
