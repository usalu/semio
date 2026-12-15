import {afterEach,beforeEach,expect,spyOn,test} from "bun:test";
import {createIssuedResourceControlV1,createRenewableIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {noteScriptProcessActivityV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {ProgressDeadlineExpiredV1,progressDeadlinePolicyV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";
import {repositoryCompilerDeadlinePolicyV1} from "../🟦️.ts";

const hour=3_600_000,units=2150,real=Date.now(),monotonic=performance.now();
let elapsed=0,epoch=real,restore:(()=>void)[]=[];
beforeEach(()=>{epoch+=100*hour;elapsed=0;const date=spyOn(Date,"now").mockImplementation(()=>epoch+elapsed),clock=spyOn(performance,"now").mockImplementation(()=>monotonic+epoch-real+elapsed);restore=[()=>date.mockRestore(),()=>clock.mockRestore()];});
afterEach(()=>{for(const undo of restore)undo();});
const advance=(value:number,progress:boolean)=>{elapsed=value;if(progress)noteScriptProcessActivityV1();};
const release=<T>(run:(production:ReturnType<typeof createIssuedResourceControlV1>,cargo:ReturnType<typeof createIssuedResourceControlV1>)=>T)=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:release-deadline",maximumElapsedMilliseconds:0},{},epoch),async original=>{
 advance(0,true);
 const parent=createIssuedResourceControlV1(original,"native:driver",0),production=createRenewableIssuedResourceControlV1(parent,repositoryCompilerDeadlinePolicyV1("production",4*hour,{},"release"),0),cargo=createRenewableIssuedResourceControlV1(production,progressDeadlinePolicyV1("native-release",units,{}),units);
 return run(production,cargo);
});

test("a 2150-unit release build with continuous progress outlives four hours",()=>release((production,cargo)=>{
 for(let at=0.5*hour;at<=5*hour;at+=0.5*hour){advance(at,true);expect(production.remainingMilliseconds()!).toBeGreaterThan(0);expect(cargo.remainingMilliseconds()!).toBeGreaterThan(0);}
 advance(23*hour,true);expect(cargo.remainingMilliseconds()!).toBeGreaterThan(0);
 advance(24*hour+1,true);expect(()=>cargo.remainingMilliseconds()).toThrow(/maximum duration/u);
}));

test("an idle release build still expires after the idle window",()=>release((production,cargo)=>{
 advance(5*hour,true);
 advance(5*hour+0.9*hour,false);expect(cargo.remainingMilliseconds()!).toBeGreaterThan(0);
 advance(5*hour+1.1*hour,false);
 let failure:unknown;try{cargo.remainingMilliseconds();}catch(error){failure=error;}
 expect(failure).toBeInstanceOf(ProgressDeadlineExpiredV1);expect((failure as ProgressDeadlineExpiredV1).reason).toBe("idle");
}));
