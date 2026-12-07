import {expect, test} from "bun:test";
import Ajv from "ajv";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import vector from "../../🎟️ticket/🧪️tests/merge.json" with {type:"json"};
import {applySchedulerEventV1,decideSubmitV1,emptySchedulerStateV1,schedulerJobPartsV1,schedulerTicketStateV1,SCHEDULER_POLICY_V1 as policy,type JobRequestV1,type SchedulerEventV1} from "../../🟦️.ts";

test("merged admission preserves exact verdicts for late same-key watchers",()=>{
    const state=emptySchedulerStateV1();
    const ajv=new Ajv({strict:false,allowUnionTypes:true});
    const validate=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Event"});
    let at=0;
    const commit=(event:SchedulerEventV1)=>{expect(validate(event)).toBe(true);applySchedulerEventV1(policy,state,event);};
    for(const row of vector.requests){
        if(row.id==="late"){
            expect(schedulerJobPartsV1(state,"owner")).toEqual(vector.parts);
            expect(state.jobs.owner!.reserveMegabytes).toBe(vector.reserve);
            commit({type:"started",at:++at,jobId:"owner",runner:"owner",reserveMegabytes:vector.reserve});
        }
        const request={...vector.base,id:row.id,key:row.key,estimate:{class:"test",floorMegabytes:row.reserve,limitMegabytes:row.reserve},
            ...row.group&&row.part?{merge:{group:row.group,part:row.part}}:{}} as JobRequestV1;
        const {outcome,events}=decideSubmitV1(policy,state,request,++at);
        expect(outcome).toEqual({kind:row.admission,jobId:row.job});
        for(const event of events)commit(event);
    }
    commit({type:"completed",at:++at,jobId:"owner",exit:"ok",parts:vector.completion} as SchedulerEventV1);
    for(const [ticket,expected] of Object.entries(vector.verdicts))expect(schedulerTicketStateV1(policy,state,ticket,at).exit).toBe(expected);
    expect(state.groupJob).toEqual({cargo:"later"});
});
