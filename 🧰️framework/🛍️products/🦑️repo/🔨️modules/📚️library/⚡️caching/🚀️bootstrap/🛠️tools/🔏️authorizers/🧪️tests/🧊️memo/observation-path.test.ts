import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,lstatSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {tmpdir} from "node:os";
import {nxAuthorizerMemoImplementationV1,replayNxAuthorizerMemoV1,replayNxAuthorizerMemoPartialV1} from "../../🧊️memo/🟦️.ts";
import cases from "./observation-path.json" with {type:"json"};

test("memo observation replay stays inside the source root",async()=>{
 const root=resolve(mkdtempSync(join(tmpdir(),"authorizer-observations-")));using db=new Database(":memory:");
 try{
  mkdirSync(join(root,"a"));const stat=lstatSync(root,{bigint:true}),directories=[{path:"",dev:String(stat.dev),ino:String(stat.ino)}];
  for(const row of cases){
   const expected=db.query("select ?1 in ('absent','directory','package') and instr('/'||?2||'/','/../')=0 as allowed").get(row.kind,row.path) as {allowed:number};
   expect(Boolean(expected.allowed),row.name).toBe(row.allowed);
   const memo={version:1,root,implementation:nxAuthorizerMemoImplementationV1(),manifest:{sources:[]},directories,observations:[row.kind==="package"?{kind:"package",from:row.path,specifier:"pkg",candidate:null,mark:null}:{kind:row.kind,path:row.path,entries:[]}],shapes:{}},signal=new AbortController().signal;
   expect((await replayNxAuthorizerMemoV1(root,memo as never,signal))!==undefined,row.name).toBe(row.allowed);
   expect((await replayNxAuthorizerMemoPartialV1(root,memo as never,signal))!==undefined,row.name).toBe(row.allowed);
  }
 }finally{rmSync(root,{recursive:true,force:true});}
});
