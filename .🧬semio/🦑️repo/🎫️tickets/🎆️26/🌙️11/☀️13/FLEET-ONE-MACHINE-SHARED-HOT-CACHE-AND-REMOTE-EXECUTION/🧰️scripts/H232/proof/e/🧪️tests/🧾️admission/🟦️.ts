/** 🛂️ The admission of generated execution services on a small declared workspace: the same rule the real inventory test applies to every actual command family, applied to authored families of every kind and to the declarations it must refuse, so it gates on every machine without the whole workspace. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json";
import {targetExecutionAdmissionV1,type ExecutionTargetV1} from "../../🧾️admission/🟦️.ts";
import fixture from "./🔣️.json";

test("the authored families are admitted or refused exactly as the fixture declares, through the independent schema and the kind the actual plugin derives",async()=>{
 const {cacheInternals}=await import("../../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs"),validate=new Ajv({strict:true,allErrors:true}).compile(schema);
 expect(fixture.cases.length).toBeGreaterThanOrEqual(4);
 for(const row of fixture.cases)expect(targetExecutionAdmissionV1(row.groups as unknown as Record<string,Record<string,ExecutionTargetV1>>,declaration=>validate(declaration) as boolean,target=>cacheInternals.targetExecutionKindV1(target)),row.name).toEqual(row.expect);
});

test("a validator that refuses everything, or a kind that is not the declared one, refuses every target",()=>{
 const groups={family:{one:{metadata:{semio:{execution:{version:1,kind:"source"}}}},two:{metadata:{semio:{execution:{version:1,kind:"source"}}}}}};
 expect(targetExecutionAdmissionV1(groups,()=>false,()=>"source")).toEqual({admitted:0,empty:[],refused:["family:one","family:two"]});
 expect(targetExecutionAdmissionV1(groups,()=>true,()=>"native")).toEqual({admitted:0,empty:[],refused:["family:one","family:two"]});
 expect(targetExecutionAdmissionV1(groups,()=>true,()=>{throw Error("refused");})).toEqual({admitted:0,empty:[],refused:["family:one","family:two"]});
 expect(targetExecutionAdmissionV1(groups,()=>true,()=>"source")).toEqual({admitted:2,empty:[],refused:[]});
});
