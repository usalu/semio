import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm,symlink} from "node:fs/promises";
import {join} from "node:path";
import {tmpdir} from "node:os";
import cases from "./🧊️directories.json";
import {nxAuthorizerMemoDirectoriesV1} from "../🧊️memo/🟦️.ts";

test("captured directory identities require canonical physical ancestors",async()=>{
 const root=await mkdtemp(join(tmpdir(),"semio-memo-"));
 try{await mkdir(join(root,"a","b"),{recursive:true});await symlink("a",join(root,"link"),"dir");
  using db=new Database(":memory:");for(const row of cases){const result=await nxAuthorizerMemoDirectoriesV1(root,row.paths);expect(result!==undefined,row.name).toBe(row.allowed);expect(db.query("select ?1 = ?2 as matches").get(Number(result!==undefined),Number(row.allowed))).toEqual({matches:1});if(result)expect(result.map(x=>x.path)).toEqual(["","a","a/b"]);}
 }finally{await rm(root,{recursive:true,force:true});}
});
