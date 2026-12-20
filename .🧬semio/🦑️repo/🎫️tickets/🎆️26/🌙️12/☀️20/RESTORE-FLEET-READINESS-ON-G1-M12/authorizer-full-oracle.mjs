import {mkdirSync,lstatSync,rmSync,symlinkSync,readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {DatabaseSync} from "node:sqlite";
import assert from "node:assert/strict";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/";
const rows=JSON.parse(readFileSync(base+"🧪️tests/🧊️memo/observation-path.json","utf8")),capture=JSON.parse(readFileSync(base+"🧪️tests/🧊️directories.json","utf8"));
const {nxAuthorizerMemoImplementationV1,nxAuthorizerMemoDirectoriesV1,verifyNxAuthorizerMemoDirectoriesV1,replayNxAuthorizerMemoV1,replayNxAuthorizerMemoPartialV1}=await import(pathToFileURL(resolve(base+"🧊️memo/🟦️.ts")).href);
const root=resolve(fileURLToPath(new URL("./🗑️generated/authorizer-full/",import.meta.url)));rmSync(root,{recursive:true,force:true});mkdirSync(join(root,"a","b"),{recursive:true});try{symlinkSync("a",join(root,"link"),"dir");}catch{}
const rootInfo=lstatSync(root,{bigint:true}),directories=[{path:"",dev:String(rootInfo.dev),ino:String(rootInfo.ino)}],db=new DatabaseSync(":memory:"),check=db.prepare("select ?1 in ('absent','directory','package') and instr('/'||?2||'/','/../')=0 as allowed");
for(const row of rows){
 const expected=!!check.get(row.kind,row.path).allowed;assert.equal(expected,row.allowed,row.name+" oracle");
 const observation=row.kind==="package"?{kind:"package",from:row.path,specifier:"pkg",candidate:null,mark:null}:{kind:row.kind,path:row.path,entries:row.kind==="directory"&&row.path==="a"?[["b","d"]]:[]};
 const memo={version:1,root,implementation:nxAuthorizerMemoImplementationV1(),manifest:{sources:[]},directories,observations:[observation],shapes:{}},signal=new AbortController().signal;
 for(const fn of [replayNxAuthorizerMemoV1,replayNxAuthorizerMemoPartialV1])assert.equal((await fn(root,memo,signal))!==undefined,expected,row.name);
}
for(const row of capture){const got=await nxAuthorizerMemoDirectoriesV1(root,row.paths);assert.equal(got!==undefined,row.allowed,row.name);}
const parent=lstatSync(join(root,".."),{bigint:true}),forged={directories:[...directories,{path:"..",dev:String(parent.dev),ino:String(parent.ino)}],manifest:{sources:[{path:"../file.ts"}]}};
assert.equal(await verifyNxAuthorizerMemoDirectoriesV1(root,forged,new AbortController().signal),false);
db.close();console.log("full memo module agrees with SQLite and fixtures");
