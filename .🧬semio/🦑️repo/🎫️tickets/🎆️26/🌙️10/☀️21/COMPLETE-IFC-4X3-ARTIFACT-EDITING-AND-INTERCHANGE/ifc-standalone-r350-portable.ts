/** 📦 Applies one canonical editable column lexeme to native publication and draft replay. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {app,prototype} from "./ifc4-rail-depth-client-candidate.ts";
import {updates as decimal} from "./ifc-standalone-r349-portable.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const edition=resolve(prototype,"edition.ts");
const owner=[...decimal.keys()].find(path=>path.endsWith("/name-owner.ts"));
assert.ok(owner);
const unit=resolve(prototype,"../../../../..","🔎️details/✏️edit/column-depth-lexeme.ts");
function one(source:string,before:string,after:string):string{
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
}
function scopeImport(target:string){
  const path=relative(dirname(target),unit).replaceAll("\\","/");
  return 'import {readColumnDepthLexeme} from '+JSON.stringify(path.startsWith(".")?path:"./"+path)+';\n';
}

export const updates=new Map(decimal);
updates.set(unit,readFileSync(resolve(import.meta.dirname,"ifc-column-depth-lexeme.ts"),"utf8"));
let native=updates.get(owner)!;
const helperStart=native.indexOf("function columnDepthLexeme("),helperEnd=native.indexOf("const railDecimalEqual=",helperStart);
assert.ok(helperStart>=0&&helperEnd>helperStart);
native=native.slice(0,helperStart)+
  'function columnDepthLexeme(input:string):string{\n const value=readColumnDepthLexeme(input);\n if(value===undefined)throw Error("ifc.depth.value");\n return value;\n}\n'+native.slice(helperEnd);
updates.set(owner,scopeImport(owner)+native);

let session=readFileSync(edition,"utf8");
const command=session.indexOf("  setColumnDepthStagedAtRevision("),wall=session.indexOf("  setWallDepthStagedAtRevision(",command);
assert.ok(command>=0&&wall>command);
const stage=one(session.slice(command,wall),'const captured={...edit};',
  'const value=readColumnDepthLexeme(edit.value);if(value===undefined)return Promise.reject(Error("ifc.depth.value"));const captured={...edit,value};');
session=session.slice(0,command)+stage+session.slice(wall);
updates.set(edition,scopeImport(edition)+session);

let view=readFileSync(app,"utf8");
view=one(view,'const command={kind:"setColumnDepth",product,value} as const;',
  'const nativeValue=readColumnDepthLexeme(value);if(nativeValue===undefined)return;const command={kind:"setColumnDepth",product,value:nativeValue} as const;');
updates.set(app,scopeImport(app)+view);

const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text),bytes:Buffer.byteLength(text)}));
if(import.meta.main)await standaloneReleaseCommand({
  app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
  scope:"ifc-standalone-column-decimal-publication",updates,plan,planFile:"ifc-standalone-r350-plan.json",
});
