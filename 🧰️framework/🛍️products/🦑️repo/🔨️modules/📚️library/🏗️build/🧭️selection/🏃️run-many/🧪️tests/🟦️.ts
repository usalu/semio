import {expect,test} from "bun:test";
import Ajv from "ajv";
import {readRunRequestV1,readRunManyRequestV1,readExecRequestV1} from "../🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1,type RepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import exec from "./exec.json" with {type:"json"};
import single from "./single.json" with {type:"json"};
import many from "./🔣️.json" with {type:"json"};

test("Original task argv matches the neutral cases and recognized request schemas",()=>{
 const ajv=new Ajv({strict:true});
 ajv.addSchema(schema,"task-argv");
 for(const [command,fixture,read,ref] of [
  ["exec",exec,readExecRequestV1,"task-argv#/definitions/Exec"],
  ["run",single,readRunRequestV1,"task-argv#/definitions/SingleTask"],
  ["run-many",many,readRunManyRequestV1,"task-argv"],
 ] as const){
  const valid=ajv.compile({$ref:ref});
  for(const row of fixture.accepted){
   const actual=JSON.parse(JSON.stringify(read([command,...row.arguments])));
   expect(valid(actual),JSON.stringify(valid.errors)).toBe(true);
   expect(actual).toEqual(row.request);
  }
  for(const row of fixture.refused){let thrown:unknown;try{read([command,...row.arguments]);}catch(error){thrown=error;}expect(isRepoErrorV1(thrown),row.error).toBe(true);expect(renderRepoErrorV1(thrown as RepoErrorV1,"en")).toContain(row.error);}
 }
});

test("Pinned plan admission matches the Original graph scope and literal argument tail",async()=>{
 const {buildInvocationGraphSelectionV1}=await import("../../../🕸️graph/🚪️admission/🟦️.ts");
 const {default:fixture}=await import("./pinned-plan.json",{with:{type:"json"}});
 const {buildBooleanOptionV1,buildOptionsV1}=await import("../../📥️options/🟦️.ts");
 const {buildChangedFilesCommandsV1}=await import("../../🟦️.ts");

 const valid=new Ajv({strict:true}).compile(schema);
 for(const row of fixture.accepted){
  expect(buildInvocationGraphSelectionV1(row.argv)).toEqual(row.scope);
  const request=JSON.parse(JSON.stringify(row.argv[0]==="run"?readRunRequestV1(row.argv):readRunManyRequestV1(row.argv)));
  if(row.argv[0]!=="run")expect(valid(request),JSON.stringify(valid.errors)).toBe(true);
  expect(request.args).toEqual(row.forwarded);
  if(row.git)expect(buildChangedFilesCommandsV1(row.argv)).toEqual(row.git);
  if("files" in row){
   const all=buildBooleanOptionV1(row.argv,"all")??false;
   expect(all).toBe(row.all!);
   expect(all?[]:buildOptionsV1(row.argv,["files"]).flatMap(value=>value.split(",").filter(Boolean))).toEqual(row.files!);
  }
 }
});
