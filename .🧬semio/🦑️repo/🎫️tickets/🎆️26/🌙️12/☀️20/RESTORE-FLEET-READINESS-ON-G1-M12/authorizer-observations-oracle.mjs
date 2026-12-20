import {readFileSync} from "node:fs";
import {resolve,join,isAbsolute} from "node:path";
import {DatabaseSync} from "node:sqlite";
import assert from "node:assert/strict";
import Ajv from "ajv";
import ts from "typescript";
const base="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/";
const rows=JSON.parse(readFileSync(base+"🧪️tests/🧊️memo/observation-path.json","utf8")),valid=new Ajv({strict:false}).compile({type:"array",items:{type:"object",required:["name","kind","path","allowed"],properties:{name:{type:"string"},kind:{type:"string"},path:{type:"string"},allowed:{type:"boolean"}}}});assert.equal(valid(rows),true);
const tree=ts.createSourceFile("memo.ts",readFileSync(base+"🧊️memo/🟦️.ts","utf8"),ts.ScriptTarget.Latest,true),names=["nxAuthorizerMemoPathSafeV1","nxAuthorizerMemoObservationsSafeV1","replayNxAuthorizerMemoV1","replayNxAuthorizerMemoPartialV1"],nodes=tree.statements.filter(n=>ts.isFunctionDeclaration(n)&&names.includes(n.name?.text));
const code=ts.transpileModule(nodes.map(n=>n.getText(tree).replace(/^export /u,"")).join("\n")+";return {replayNxAuthorizerMemoV1,replayNxAuthorizerMemoPartialV1};",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
let touched=[];const pool=async(rs,fn,signal)=>{for(const r of rs){signal.throwIfAborted();if(!await fn(r))return false;}return true;},record=async path=>{touched.push(path);return true;};
const api=new Function("resolve","join","isAbsolute","nxAuthorizerMemoImplementationV1","buildSourceCapacityV1","verifyNxAuthorizerMemoDirectoriesV1","pool","absentV1","listedV1","memoSourceBudgetV1","readRememberedV1",code)(resolve,join,isAbsolute,()=>"impl",()=>true,async()=>true,pool,record,record,()=>({exceeded:()=>false}),async()=>new Uint8Array());
const db=new DatabaseSync(":memory:"),check=db.prepare("select ?1 in ('absent','directory','package') and instr('/'||?2||'/','/../')=0 as allowed"),root=resolve(".");
for(const row of rows){const expected=!!check.get(row.kind,row.path).allowed;assert.equal(expected,row.allowed,row.name+" oracle");for(const fn of Object.values(api)){touched=[];const memo={version:1,root,implementation:"impl",manifest:{sources:[]},directories:[],observations:[row.kind==="package"?{kind:"package",from:row.path,specifier:"pkg",candidate:null,mark:null}:{kind:row.kind,path:row.path,entries:[]}],shapes:{}};const got=await fn(root,memo,new AbortController().signal);assert.equal(got!==undefined,expected,row.name);if(!expected)assert.equal(touched.length,0,row.name+" touched filesystem");}}
db.close();console.log("memo observation replay agrees with SQLite on "+rows.length+" cases");
