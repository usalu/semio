/** 📐️ Contract: the canonical request shape gives an rlib-only unit that runs no LTO anyway `-C lto=off`, drops `-C strip` from it, names the workspace frame `.` and spells the crate root relative for every unit whose compiler runs in the workspace root, exactly like an independent Python model, idempotently, and so makes the normal unit and the host dependency of one crate a single command line.
 * @see ./🐍️oracle/🐍️.py
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {appliedCanonRulesV1,canonicalFrameNameArgumentsV1,canonicalLtoArgumentsV1,canonicalRequestArgumentsV1,canonicalSourceSpellingArgumentsV1,canonicalStripArgumentsV1,UNIT_CANON_POLICY_V1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type Case=Readonly<{name?:string;cwd:string;workspace:string|null;args:readonly string[]}>;
const python=requireTestToolV1("python"),oracleFile=join(import.meta.dir,"./🐍️oracle/🐍️.py");
const model=(cases:readonly Case[]):{args:string[];rules:string[]}[]=>{const run=spawnSync(python,["-I",oracleFile],{input:JSON.stringify({cases}),encoding:"utf8",maxBuffer:1<<26});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const ours=(item:Case)=>({args:[...canonicalRequestArgumentsV1(item.args,item.cwd,item.workspace??undefined)],rules:[...appliedCanonRulesV1(item.args,item.cwd,item.workspace??undefined)]});
let seed=1206;const next=(limit:number)=>{seed=(seed*1103515245+12345)%2147483648;return Math.floor(seed/2147483648*limit);};
const pick=<T,>(rows:readonly T[]):T=>rows[next(rows.length)]!;
const generated=(count:number):Case[]=>Array.from({length:count},()=>{
 const spell=(name:string):string[]=>pick([["-C",name],["-C"+name],["--codegen",name],["--codegen="+name]]);
 const options=[pick(["lto=off","lto=thin","lto=fat","",""]),pick(["opt-level=0","opt-level=1","opt-level=3","opt-level=s","","",""]),pick(["codegen-units=1","codegen-units=16","codegen-units=256",""]),pick(["strip=debuginfo","strip=symbols","strip=none","",""]),pick(["embed-bitcode=no","","linker-plugin-lto",""]),pick(["lto=off","","",""])].filter(name=>name!=="").flatMap(spell);
 const types=pick([[],["lib"],["rlib"],["bin"],["proc-macro"],["lib","rlib"],["lib","proc-macro"],["cdylib"]]).flatMap(type=>pick([["--crate-type",type],["--crate-type="+type]]));
 const unstable=pick([[],[],[],["-Z","threads=0"],["-Z","dylib-lto"],["-Zthinlto=no"],["-O"]]);
 const cwd=pick(["/work/ws","/work/ws/","/work/ws/pkg","/reg/foo-1.0.0"]),workspace=pick(["/work/ws","/work/ws/",null,"/other"]);
 const remap=pick([["--remap-path-prefix=/work/ws=."],["--remap-path-prefix=/work/ws=pkg-0.1.0"],["--remap-path-prefix","/work/ws/pkg=pkg-0.1.0"],["--remap-path-prefix=/work/ws/=x"],["--remap-path-prefix=/reg/foo-1.0.0=foo-1.0.0"],[]]);
 const out=pick([["--out-dir","o"],["--out-dir=o"],["--out-dir","o"],[]]);
 return{cwd,workspace,args:["--crate-name","c","--edition=2024",pick(["s.rs","s.rs","/work/ws/s.rs","/work/ws/pkg/s.rs","/elsewhere/s.rs","pkg/s.rs"]),...types,"--emit=dep-info,link",...options,...unstable,...remap,...out]};
});

test("the named cases are the canonical command lines and the rules named, and the Python model agrees",()=>{
 const cases=fixture.cases as readonly (Case&{want:readonly string[];rules:readonly string[]})[],answers=model(cases);
 cases.forEach((item,at)=>{
  expect(ours(item),item.name).toEqual({args:[...item.want],rules:[...item.rules]});
  expect(answers[at],item.name).toEqual({args:[...item.want],rules:[...item.rules]});
 });
});

test("500 generated command lines (all spellings of the options, every crate type, remaps of the root, of a package and of the registry) equal the Python model and are idempotent",()=>{
 const cases=generated(500),answers=model(cases);
 let changed=0;
 cases.forEach((item,at)=>{
  const mine=ours(item);
  expect(mine,JSON.stringify(item)).toEqual(answers[at]!);
  expect(canonicalRequestArgumentsV1(mine.args,item.cwd,item.workspace??undefined),"idempotent").toEqual(mine.args);
  if(mine.rules.length>0)changed++;
 });
 expect(changed).toBeGreaterThan(60);
 expect(changed).toBeLessThan(450);
});

test("a rule that changes nothing returns the very same array, so a caller can tell cheaply",()=>{
 const plain=["--crate-name","c","--crate-type","lib","--out-dir","o","-C","opt-level=3","-C","codegen-units=16"];
 expect(canonicalLtoArgumentsV1(plain)).toBe(plain);
 expect(canonicalStripArgumentsV1(plain)).toBe(plain);
 expect(canonicalFrameNameArgumentsV1(plain,"/w","/w")).toBe(plain);
 expect(canonicalFrameNameArgumentsV1(plain,"/w",undefined)).toBe(plain);
 expect(canonicalSourceSpellingArgumentsV1(plain,"/w","/w")).toBe(plain);
});

test("the crate as a normal unit and as the host dependency of a build script or proc-macro is one command line (the measured same-crate-twice compile)",()=>{
 const byName=(name:string)=>(fixture.cases as readonly {name:string;want:string[]}[]).find(row=>row.name.startsWith(name))!;
 expect(byName("normal unit").want).toEqual(byName("host dependency").want);
 expect(byName("path dependency").want).toEqual(byName("member").want);
});

test("the policy names the rules the code applies and nothing else",()=>{
 expect([...UNIT_CANON_POLICY_V1.rules].sort()).toEqual(["frame-name","lto-unoptimized","source-spelling","strip-unlinked"]);
 expect(new Set((fixture.cases as readonly {rules:string[]}[]).flatMap(row=>row.rules))).toEqual(new Set(UNIT_CANON_POLICY_V1.rules));
});
