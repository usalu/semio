/** 💤️ Contract: a change that no owner reads never restarts a pass over the owners, and a stream of edits during a read ends in a bounded number of scans however long it is (replayed from the language-agnostic fixture, with an independent set model as the second implementation of the rule).
 * @see ../🟦️.ts
 * @see ./🔣️replay.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {createTakenMemoV1} from "../../../📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs";
import {followBoundV1} from "../../🔁️inventory-rounds/🟦️.ts";
import {idleChangeTextV1,idleChangeV1} from "../🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️replay.json" with {type:"json"};

const taken=()=>{const memo=createTakenMemoV1({holds:()=>true,retain:()=>{}});for(const [name,paths] of Object.entries(fixture.owners))memo.remember(name,{key:"k",project:{name},rows:paths.map(path=>({kind:"file",path}))});return memo;};

const replay=(passes:readonly (readonly string[])[],decide:(moved:readonly string[],forget:(moved:readonly string[])=>number)=>boolean)=>{
  let scans=0,rounds=0;
  for(const edits of passes){
    scans++;
    if(edits.length===0)return {scans,sealed:"quiet"};
    if(decide(edits,moved=>{const memo=taken(),before=memo.size;memo.evictReferencing(moved);return before-memo.size;}))return {scans,sealed:"idle"};
    if(followBoundV1({round:rounds,limit:fixture.limit,sealable:true})==="seal")return {scans,sealed:"bound"};
    rounds++;
  }
  return {scans,sealed:"open"};
};

const model=(moved:readonly string[],forget:(moved:readonly string[])=>number)=>{
  const read=new Set(Object.values(fixture.owners).flat());
  const expected=moved.filter(path=>read.has(path)).length;
  const answered=moved.length>0&&forget(moved)===0;
  expect(answered).toBe(moved.length>0&&expected===0);
  return answered;
};

for(const stream of fixture.streams){
  test("replay: "+stream.name,()=>{
    const real=replay(stream.passes,(moved,forget)=>idleChangeV1({moved,forgotten:forget}));
    expect(real).toEqual({scans:stream.scans,sealed:stream.sealed});
    expect(replay(stream.passes,model)).toEqual(real);
    expect(real.scans).toBeLessThanOrEqual(fixture.limit+1);
  });
}

test("a stream of 500 edits, none read by an owner, costs one scan; 500 read edits stop at the bound",()=>{
  const idle=Array.from({length:500},(_,at)=>["elsewhere/"+at]),read=Array.from({length:500},()=>["a/src"]);
  expect(replay(idle,(moved,forget)=>idleChangeV1({moved,forgotten:forget})).scans).toBe(1);
  expect(replay(read,(moved,forget)=>idleChangeV1({moved,forgotten:forget})).scans).toBe(fixture.limit+1);
});

test("an empty move is never idle and the count is asked once",()=>{
  let asked=0;
  expect(idleChangeV1({moved:[],forgotten:()=>{asked++;return 0;}})).toBe(false);
  expect(asked).toBe(0);
  expect(idleChangeV1({moved:["x"],forgotten:()=>{asked++;return 0;}})).toBe(true);
  expect(asked).toBe(1);
});

test("the taken memo counts the owners that read a path without forgetting them",()=>{
  const memo=taken();
  expect(memo.countReferencing(["a/src"])).toBe(1);expect(memo.countReferencing(["nowhere"])).toBe(0);expect(memo.size).toBe(3);
});

test("the idle line is English and German from its schema",()=>{
  const ajv=new Ajv({strict:false}),check=ajv.compile({type:"object",required:["en","de"],properties:{en:{type:"string",pattern:"^[^{}]*$"},de:{type:"string",pattern:"^[^{}]*$"}}});
  const text=idleChangeTextV1(2,3,["a","b"]);
  expect(check(text)).toBe(true);expect(text.en).toContain("3 path(s)");expect(text.de).toContain("a, b");
  expect(Object.keys(schema.$defs.Texts.const.sealed)).toEqual(["en","de"]);
});
