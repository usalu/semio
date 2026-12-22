import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
import {validateTaxonomyTree} from "./../🗿️taxonomy-validation/🟦️.ts";
import {policyModeCompletenessBreaches} from "./../../../../../🦑️repo/🔨️modules/📚️library/⚖️laws/🧩️plugin-consistency/🗺️taxonomy-shape/🟦️.ts";
import fixture from "./mode-ownership.json" with {type:"json"};

test("mode collection package is not a mode while incomplete modes still fail",()=>{
 const base=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!base)throw Error("SEMIO_TEST_ARTIFACT_DIR must name a ticket output directory");const root=mkdtempSync(join(base,"mode-")),owner="owner",plugin=join(root,owner),modes=join(plugin,"🗿️artifacts","🧱️block","🏅️standards","🔖️1","🪆️subsets","✳️any","✏️editor","🎭️modes");
 const db=new Database(":memory:");try{
  db.exec("create table item(name text,mode integer); create table required(name text)");for(const row of fixture.directories){mkdirSync(join(modes,row.name),{recursive:true});db.query("insert into item values (?,?)").run(row.name,Number(row.mode));}for(const child of fixture.required)db.query("insert into required values (?)").run(child);
  const expected=db.query("select item.name,required.name child from item cross join required where item.mode=1 order by item.name,required.name").all() as {name:string,child:string}[];
  const catalog=validateTaxonomyTree(plugin,"fixture").filter(x=>x.includes(": mode ")&&x.includes("is missing required child"));
  expect(catalog.sort()).toEqual(expected.map(row=>`fixture: mode "✳️any/✏️editor/${row.name}" is missing required child "${row.child}"`).sort());
  const policy=policyModeCompletenessBreaches(root,[{dir:"",libRelPath:"",role:"",ownerRel:owner,pluginId:"fixture"}]).filter(x=>x.kind==="taxonomy/mode-completeness");
  expect(policy.map(row=>row.summary).sort()).toEqual(expected.map(row=>`"${owner}/🗿️artifacts/🧱️block/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/${row.name}" is missing required mode child dir "${row.child}"`).sort());
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});
