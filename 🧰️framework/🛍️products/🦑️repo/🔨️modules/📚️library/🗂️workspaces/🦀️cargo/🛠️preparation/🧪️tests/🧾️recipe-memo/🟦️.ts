/** 🧾️ Contract: the memory of a finished recipe returns exactly the observation it was given, refuses a torn, foreign or oversized file instead of throwing, and a remembered observation whose custody moved is run again instead of failing the preparation, while one that still holds is served without a run. The remembered file equals the language-agnostic vector.
 * @see ../../🧾️recipe-memo/🟦️.ts
 * @see ../../../🟦️.ts `retainedCargoRecipeAttemptV1` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {cargoPreparationSourceRootV1} from "../../🧾️custody/🟦️.ts";
import {cargoRecipeMemoPathV1,cargoRecipeMemoStoreV1} from "../../🧾️recipe-memo/🟦️.ts";
import {retainedCargoRecipeAttemptV1} from "../../../🟦️.ts";
import vector from "./🔣️.json" with {type:"json"};

const scratch=()=>{const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR is required");mkdirSync(output,{recursive:true});return mkdtempSync(join(output,"recipe-memo-"));};
function fixture(){
 const base=scratch(),root=cargoPreparationSourceRootV1(),sourceRoot=root,script=join(sourceRoot,vector.script),storage={version:1 as const,directory:join(base,"memo"),leaseDirectory:join(base,"leases"),program:join(base,"program.ts")};
 mkdirSync(storage.directory,{recursive:true});
 const file=(path:string)=>({kind:"file" as const,path,sha256:vector.digest});
 const observation={version:1 as const,root,sourceRoot,script,command:[...vector.command],sources:[file(script)],resolverInputs:[],inputs:[file(join(root,"🗑️generated","recipe-memo-in.txt"))],outputs:[file(join(root,"🗑️generated","recipe-memo-out.txt"))],resolutions:[]};
 return {base,root,storage,observation,store:cargoRecipeMemoStoreV1(storage,root,join(base,"scratch"))};
}

test("a written observation reads back exactly and the file name is the independent digest of the vector",()=>{
 const {root,storage,observation,store}=fixture();
 store.write(vector.key,observation);
 expect(store.read(vector.key)).toEqual(observation);
 expect(cargoRecipeMemoPathV1(storage,root,vector.key).startsWith(storage.directory)).toBe(true);
 expect(cargoRecipeMemoPathV1(storage,root,vector.key).endsWith(vector.suffix)).toBe(true);
 expect(cargoRecipeMemoPathV1(storage,root,vector.key)).not.toBe(cargoRecipeMemoPathV1(storage,root,vector.key+"x"));
 expect(store.read(vector.key+"x")).toBeUndefined();
});

test("a torn, foreign or oversized file answers nothing",()=>{
 const {root,storage,observation,store}=fixture(),path=cargoRecipeMemoPathV1(storage,root,vector.key);
 writeFileSync(path,"{\"version\":1,");expect(store.read(vector.key)).toBeUndefined();
 writeFileSync(path,JSON.stringify({...observation,root:"/elsewhere"}));expect(store.read(vector.key)).toBeUndefined();
 writeFileSync(path,JSON.stringify({...observation,version:2}));expect(store.read(vector.key)).toBeUndefined();
 writeFileSync(path,JSON.stringify(observation));expect(store.read(vector.key)).toEqual(observation);
});

const drive=(plan:Generator<{operation:string},unknown,unknown>,answer:(step:{operation:string})=>unknown)=>{let step=plan.next();const seen:string[]=[];while(!step.done){seen.push(step.value.operation);step=plan.next(answer(step.value));}return {value:step.value,seen};};

test("a remembered observation that holds is served without a run, one that moved runs the recipe, and a live batch observation is never optional",()=>{
 const {root,observation}=fixture(),ran={value:{...observation,command:["ran"]}},settle=function*(){yield{operation:"recipe"};return ran.value;} as never;
 const served=drive(retainedCargoRecipeAttemptV1(1,observation,root,observation.script,settle,true) as never,()=>undefined);
 expect(served.value).toEqual(observation);expect(served.seen).toEqual(["current"]);
 const moved=drive(retainedCargoRecipeAttemptV1(1,observation,root,observation.script,settle,true) as never,step=>step.operation==="current"?false:undefined);
 expect(moved.value).toEqual(ran.value);expect(moved.seen).toEqual(["current","recipe"]);
 const later=drive(retainedCargoRecipeAttemptV1(2,observation,root,observation.script,settle,true) as never,()=>undefined);
 expect(later.seen).toEqual(["recipe"]);
 const first=retainedCargoRecipeAttemptV1(1,observation,root,observation.script,settle,false) as unknown as Generator<{operation:string;optional?:true}>;
 expect(first.next().value).toEqual({operation:"current",path:observation.script,root,observation});
});
