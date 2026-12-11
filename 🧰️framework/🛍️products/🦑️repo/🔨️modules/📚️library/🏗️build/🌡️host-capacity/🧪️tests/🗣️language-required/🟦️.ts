/** 🗣️ Contract: `repo capacity` has no default language. A call without a chosen language ends in the usage refusal `host-capacity.language-required` (class `usage`, exit 2 at the boundary) that renders in English and German with the usage, never in a crash; a chosen language (flag before `--`, `SEMIO_LANGUAGE`, locale, operating system) lets the command go on. The cases live in `🔣️.json` and are decided a second time by `🐍️.py`.
 * @see ../../⌨️command/🟦️.ts `runCapacityCommandV1` */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
import {runCapacityCommandV1} from "../../⌨️command/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

const oracle=JSON.parse(spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🔣️.json",import.meta.url))],{encoding:"utf8"}).stdout) as (string|null)[];

test("the oracle and the corpus agree on every language choice",()=>{
 expect(oracle).toEqual(corpus.cases.map(row=>row.language));
});

test("a capacity command without a chosen language refuses with a bilingual usage error and with a language it goes on",async()=>{
 for(const row of corpus.cases){
  const written:string[]=[],args=["frobnicate",...row.args.slice(1)];
  let error:unknown;
  try{await runCapacityCommandV1(args,{environment:row.environment,write:line=>written.push(line),osLanguages:()=>row.os});}catch(caught){error=caught;}
  expect(isRepoErrorV1(error),row.name).toBe(true);
  const refusal=error as {code:string;key:string};
  if(row.language===null){
   expect(refusal.code,row.name).toBe("usage");expect(refusal.key,row.name).toBe("build.host-capacity.language-required");
   const english=renderRepoErrorV1(refusal as never,"en"),german=renderRepoErrorV1(refusal as never,"de");
   expect(english).toContain("No language selected");expect(english).toContain("--language=en|de");
   expect(german).toContain("Keine Sprache");expect(german).toContain("--language=en|de");
  }else{
   expect(refusal.key,row.name).toBe("build.host-capacity.expected-repo-capacity-status-run");
  }
  expect(written,row.name).toEqual([]);
 }
});
