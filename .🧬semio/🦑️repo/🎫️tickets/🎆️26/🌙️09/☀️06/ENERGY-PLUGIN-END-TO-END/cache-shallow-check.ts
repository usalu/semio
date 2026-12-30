import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import { applyPatch } from "diff";
import { parseBuildCacheArgumentsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🟦️.ts";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts";
const after=applyPatch(readFileSync(path,"utf8"),readFileSync(new URL("./cache-shallow-stored.patch",import.meta.url),"utf8"),{fuzzFactor:0});assert.notEqual(after,false);
const s=after as string, branch=s.slice(s.indexOf(" return args.length===2"),s.indexOf("||args[0]===\"tools\"",s.indexOf(" return args.length===2")));
const fn=new Function("args","separator","repo",branch.trim().replace(/\|\|\s*$/u,"")+";");
const cases=[[["cache","status"],true],[["cache","status","--json"],true],[["--tool=nx","cache","status"],true],[["cache","status","--deep"],false],[["cache","status","--tasks"],false],[["cache","status","--area=x"],false],[["cache","status","--","--deep"],false],[["cache","verify"],false]] as const;
const db=new Database(":memory:");for(const [argv,expected] of cases){const sep=argv.indexOf("--" as never),repo=sep<0?argv:argv.slice(0,sep),args=repo.filter(x=>!x.startsWith("--"));const actual=fn(args,sep,repo);const sql=db.query("select ?1 = 2 and ?2 = -1 and ?3 = 1 as ok").get(args.length,sep,Number(repo.every(x=>!x.startsWith("--")||x==="--json"||/^--(?:language|tool|workers)=[^=]+$/u.test(x)))) as any;assert.equal(Boolean(actual),expected);assert.equal(Boolean(sql.ok)&&args[0]==="cache"&&args[1]==="status",expected);}
assert.deepEqual(parseBuildCacheArgumentsV1("nx",["status"]),{operation:"status"});assert.deepEqual(parseBuildCacheArgumentsV1("nx",["status","--tasks"]),{operation:"status"});console.log("PASS detached branch, SQLite vector model and task cache parser");
