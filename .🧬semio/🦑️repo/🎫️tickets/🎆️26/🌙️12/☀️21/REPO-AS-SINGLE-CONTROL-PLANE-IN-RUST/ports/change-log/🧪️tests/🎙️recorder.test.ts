import {expect,test} from "bun:test";
import Ajv2020 from "ajv/dist/2020.js";
import schema from "../🧬️schema/🎙️recorder.json" with {type:"json"};
import cases from "./🎙️recorder.json" with {type:"json"};
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";

test("the cases are admitted by the schema",()=>{
 const ajv=new Ajv2020({strict:true,strictTuples:false}).addSchema(schema,"recorder");
 expect([ajv.validate("recorder#/definitions/Cases",cases),ajv.errors]).toEqual([true,null]);
});

/** 🔮️ A second reading of the rule from notifications to rows. */
test.each(cases.translate)("translate: $name",({notifications,rows,everything,ends})=>{
 const found=new Map<string,boolean>();let all=false,over=false;
 for(const [kind,value] of notifications as [string,string|number|undefined][]){
  if(kind==="moved"){all=true;over=true;}
  else if(kind==="slept")all||=(value as number)>=cases.sleptMilliseconds;
  else if(kind==="overflow"&&value==="")all=true;
  else found.set(value as string,(found.get(value as string)??false)||kind!=="changed");
 }
 expect([[...found].sort(([left],[right])=>left<right?-1:1),all,over]).toEqual([rows as [string,boolean][],everything,ends]);
});

/** 🪞️ What the recorder must cover is what really differs on this file system. */
test.each(cases.scenarios.filter(row=>row.differs!=="cannot"))("scenario: $name",({before,operations,differs})=>{
 const root=mkdtempSync(join(tmpdir(),"recorder-"));
 const apply=([kind,path,to]:string[]):void=>{
  const at=join(root,path!);
  if(kind==="write"){mkdirSync(dirname(at),{recursive:true});writeFileSync(at,String(Math.random()));}
  else if(kind==="folder")mkdirSync(at,{recursive:true});
  else if(kind==="remove")rmSync(at,{recursive:true});
  else renameSync(at,join(root,to!));
 };
 const listing=():Map<string,string>=>new Map((readdirSync(root,{recursive:true}) as string[]).map(path=>[path.replaceAll("\\","/"),lstatSync(join(root,path)).isDirectory()?"folder":readFileSync(join(root,path),"utf8")]));
 try{
  (before as string[][]).forEach(apply);
  const old=listing();
  (operations as string[][]).forEach(apply);
  const now=listing();
  expect([...new Set([...old.keys(),...now.keys()])].filter(path=>old.get(path)!==now.get(path)).sort()).toEqual(differs as string[]);
 }finally{rmSync(root,{recursive:true,force:true});}
});
