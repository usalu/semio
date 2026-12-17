/** 🗜️ Contract: the staged index digest tallies changes, opens the heaviest folders within a row limit, picks spread excerpts, clips patches on UTF-8 line ends, parses raw numstat records and counts the staged areas; the corpus is language-agnostic and `🐍️.py` recomputes every verdict independently. */
import {expect,setDefaultTimeout,test} from "bun:test";
import Ajv from "ajv";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {EXCERPT_CHURN_LIMIT,clipPatch,compareCodePoints,digestTally,digestTreeRows,excerptPicks,parseRawNumstat,renderDigestRow,renderDigestTally} from "../🟦️.ts";
import {stagedAreaCounts} from "../../🔸️bullets/🟦️.ts";
import corpus from "./🔣️.json";
import schema from "./🧬️schema/🔣️.json";

setDefaultTimeout(120000);
const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1();
test("the constants match the corpus",()=>{expect(EXCERPT_CHURN_LIMIT).toBe(corpus.constants.excerptChurnLimit);});
for(const[index,row]of corpus.tally.entries())test("tally "+index,()=>{expect(digestTally(row.changes)).toEqual(row.expected);expect(renderDigestTally(row.expected)).toBe(row.rendered);});
for(const[index,row]of corpus.tree.entries())test("tree "+index+" within "+row.limit+" rows",()=>{expect(digestTreeRows(row.changes,row.limit).map(renderDigestRow)).toEqual(row.expected);});
for(const[index,row]of corpus.excerpts.entries())test("excerpt picks "+index,()=>{expect(excerptPicks(row.changes,row.max)).toEqual(row.expected);});
for(const row of corpus.clip)test("clip "+JSON.stringify(row.patch)+" to "+row.bytes,()=>{expect(clipPatch(row.patch,row.bytes)).toEqual([row.kept,row.dropped]);});
for(const[index,row]of corpus.parse.entries())test("raw numstat "+index,()=>{expect(parseRawNumstat(row.raw)).toEqual(row.expected);});
for(const[index,row]of corpus.areas.entries())test("staged areas "+index,()=>{expect(stagedAreaCounts(row.staged)).toEqual(row.expected as [string,number][]);});
test("paths compare by code point, not by UTF-16 unit",()=>{expect(compareCodePoints("ﬀ","🧰")).toBeLessThan(0);expect(compareCodePoints("a","ab")).toBeLessThan(0);expect(compareCodePoints("b","b")).toBe(0);});
test("the tree never exceeds its limit once the top level fits",()=>{const changes=Array.from({length:500},(_,index)=>({status:"M",path:`d${index%7}/s${index%13}/f${index}.ts`,added:index,removed:1,binary:false}));for(const limit of[7,20,80])expect(digestTreeRows(changes,limit).length).toBeLessThanOrEqual(limit);});
test("the corpus is closed under its schema",()=>{const ajv=new Ajv({strict:true});expect(ajv.validate(schema,corpus),JSON.stringify(ajv.errors)).toBe(true);});
test("the independent Python model reaches the same verdicts",()=>{
 if(!python)throw Error("Independent Python oracle required");
 const result=Bun.spawnSync([python,"-I",join(here,"🐍️.py"),join(here,"🔣️.json")]);
 expect(result.stderr.toString()).toBe("");expect(JSON.parse(result.stdout.toString())).toEqual({failures:[]});expect(result.exitCode).toBe(0);
});
