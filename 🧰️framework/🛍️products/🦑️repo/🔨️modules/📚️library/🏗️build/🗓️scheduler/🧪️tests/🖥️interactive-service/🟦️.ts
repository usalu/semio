import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {applySchedulerEventV1,decideSubmitV1,decideTickV1,emptySchedulerStateV1,replaySchedulerV1,schedulerLearnedPeaksV1,SCHEDULER_POLICY_V1,type JobRequestV1,type SchedulerEventV1} from "../../🟦️.ts";
import {scheduledInvocationClassV1} from "../../../🧭️invocation/🗓️schedule/🟦️.ts";

const policy={...SCHEDULER_POLICY_V1,maxPerAgent:2,maxConcurrent:4},host={budgetMegabytes:fixture.budgetMegabytes},job=(row:typeof fixture.jobs[number]):JobRequestV1=>({id:row.id,agent:"owner",workspace:"workspace",class:row.class as JobRequestV1["class"],priority:"agent",depth:0,key:row.id,estimate:{class:"capacity:explicit",floorMegabytes:row.megabytes,limitMegabytes:row.megabytes}});
const make=()=>{const state=emptySchedulerStateV1(),events:SchedulerEventV1[]=[];for(const row of fixture.jobs){const next=decideSubmitV1(policy,state,job(row),0);expect(next.outcome.kind).toBe("queued");events.push(...next.events);replaySchedulerV1(policy,next.events,state);}return{state,events};};

test("explicit operation selects service before scheduler admission",()=>{
 for(const args of [["capacity","run","--operation=interactive-service","--","vite"],["capacity","run","--operation","interactive-service","--","vite"]])expect(scheduledInvocationClassV1(args)).toBe("service");
 for(const args of [["capacity","run","--","vite","--operation=interactive-service"],["capacity","run","--memory=768","--","vite"],["run","--operation=interactive-service"]])expect(scheduledInvocationClassV1(args)).toBe("compile");
 expect(new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/JobClass"})("service")).toBe(true);
});

test("one service and both compiler slots coexist without relaxing global or memory limits",()=>{
 const db=new Database(":memory:");try{db.exec("CREATE TABLE j(id TEXT,class TEXT,mb INT)");const put=db.query("INSERT INTO j VALUES(?,?,?)");for(const row of fixture.jobs)put.run(row.id,row.class,row.megabytes);expect(db.query("SELECT count(*) AS n FROM j WHERE class='compile'").get()).toEqual({n:2});expect(db.query("SELECT sum(mb) AS n FROM j WHERE id!='service2'").get()).toEqual({n:fixture.budgetMegabytes});}finally{db.close();}
 const {state,events}=make(),started=decideTickV1(policy,state,1,host);expect(started.filter(e=>e.type==="started").map(e=>e.jobId)).toEqual(fixture.expected);replaySchedulerV1(policy,started,state);events.push(...started);expect(state.jobs.service2?.status).toBe("queued");
 const done:SchedulerEventV1={type:"completed",at:2,jobId:"service1",exit:"ok",observedPeakMegabytes:250};applySchedulerEventV1(policy,state,done);events.push(done);expect(schedulerLearnedPeaksV1([done],state)).toEqual([{class:"capacity:explicit",peakMegabytes:250,exit:"ok"}]);expect(decideTickV1(policy,state,3,host).some(e=>e.type==="started"&&e.jobId==="service2")).toBe(true);
 const low=make();expect(decideTickV1(policy,low.state,1,{budgetMegabytes:fixture.lowBudgetMegabytes}).filter(e=>e.type==="started")).toHaveLength(1);
 const limited=make();expect(decideTickV1({...policy,maxConcurrent:2},limited.state,1,host).filter(e=>e.type==="started")).toHaveLength(2);
 const replay=emptySchedulerStateV1();replaySchedulerV1(policy,events,replay);expect(replay.jobs.compile1?.status).toBe("running");expect(replay.finished.at(-1)?.jobId).toBe("service1");
});
