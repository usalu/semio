/** 🔢 Verifies Shooting inspector endpoint declarations against the shared browser contract and SQLite. */
import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const panel="✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️inspection";
const source=readFileSync(join(root,panel,"🦀️.rs"),"utf8");
const {numericLimits}=JSON.parse(readFileSync(join(root,panel,"🧪️tests/🧫️fixtures/🔣️panels.json"),"utf8"));
const {numberRangeIsValid}=await import(pathToFileURL(join(root,"🧰️framework/🔨️modules/🖱️ui/🧬️contract/🛡️limits/🟦️.ts")).href);
const db=new Database(":memory:");
try {
  const oracle=db.query(`select
    (:value is null or :low is null or :value>:low or (:value=:low and not :lowOpen))
    and (:value is null or :high is null or :value<:high or (:value=:high and not :highOpen)) as ok`);
  for(const [field,row] of Object.entries(numericLimits)){
    const clause=source.split("\n").findIndex(line=>line.includes('"'+field+'"') && line.includes("=> builder"));
    assert.ok(clause>=0,field+" inspector builder");
    const arm=source.split("\n").slice(clause,clause+2).join(" ").split(/,\s*(?:"|_)/u)[0];
    const soft = name=>{const match=new RegExp("\\."+name+"\\(([0-9._]+)\\)","u").exec(arm);return match ? Number(match[1].replaceAll("_","")):null;};
    const hard = name=>{const match=new RegExp(name+": bound\\(([0-9._]+), (true|false)\\)","u").exec(arm);return match ? {value:Number(match[1].replaceAll("_","")),exclusive:match[2]==="true",refusal:null}:null;};
    const min=soft("min"),max=soft("max"),low=hard("min"),high=hard("max"),limits={min:low,max:high};
    const accepts=value=>Boolean(oracle.get({":value":value,":low":low?.value??null,":lowOpen":Number(low?.exclusive??false),":high":high?.value??null,":highOpen":Number(high?.exclusive??false)}).ok);
    for(const value of row.allow)assert.ok(accepts(value),field+" allows "+value);
    for(const value of row.refuse)assert.ok(!accepts(value),field+" refuses "+value);
    const valid=numberRangeIsValid(min,max,"linear",null,limits,[]);
    assert.equal(valid,accepts(min)&&accepts(max),field+" Rust declaration and browser range semantics match SQLite");
    assert.ok(valid,field+" publishes valid inclusive endpoints");
  }
  console.log("Four inspector controls match the authored range vectors and SQLite.");
} finally {db.close();}
