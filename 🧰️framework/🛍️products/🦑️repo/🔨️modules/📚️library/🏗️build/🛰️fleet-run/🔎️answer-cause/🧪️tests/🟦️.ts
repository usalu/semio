import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};
import {unreadableAnswerCauseV1,unreadableAnswerTextV1,type UnreadableAnswerV1} from "../🟦️.ts";

const answers=corpus.vectors.map(row=>row.answer as UnreadableAnswerV1);

test("the policy satisfies its closed schema under Ajv, with en and de text for every cause",()=>{
 const check=new Ajv({strict:false}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Policy"});
 expect(check(policy),JSON.stringify(check.errors)).toBe(true);
 for(const row of policy.causes){expect(unreadableAnswerTextV1(row.name,"en")).toBe(row.text.en);expect(unreadableAnswerTextV1(row.name,"de")).toBe(row.text.de);}
 expect(unreadableAnswerTextV1("other","en")).toBe("other");
});

test("every vector names its cause, and the independent Python oracle names the same",()=>{
 for(const row of corpus.vectors)expect(unreadableAnswerCauseV1(row.answer as UnreadableAnswerV1),row.name).toBe(row.cause??undefined);
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"..","🔣️.json")],{input:JSON.stringify(answers),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(corpus.vectors.map(row=>row.cause));
});
