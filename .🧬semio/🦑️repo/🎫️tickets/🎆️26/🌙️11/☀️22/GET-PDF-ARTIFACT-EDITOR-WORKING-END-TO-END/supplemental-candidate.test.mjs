import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
import { makePlan, runPlan, verifySupplemental } from "./supplemental-candidate.mjs";

const identity={sha256:"a".repeat(64),component:"b".repeat(64),captureSha256:"c".repeat(64)};
const names=["startup-detail","responsive-open","find-long-run","crop-escape","text-drag-viewport","picked-replace","png-strict","compare-source","compare-keyboard","compare-wide","named-figure","named-figure-edit","accessibility-many-images","pdf-label-scope","page-label-carry"];

test("new evidence directories are unique and the deliberately failing Close probe is excluded",()=>{
    const plan=makePlan("r45s");
    assert.deepEqual(plan.map(entry=>entry.journey),names);
    assert.equal(new Set(plan.map(entry=>entry.output)).size,names.length);
    assert(plan.every(entry=>/^[a-z][a-z0-9-]{0,20}$/u.test(entry.output)));
    assert.throws(()=>makePlan("../r45"),/prefix/u);
    assert.throws(()=>makePlan("a".repeat(18)),/prefix/u);
});

test("sequential gated groups verify exact evidence and keep exercising independent cases after a failure",async()=>{
    const planned=makePlan("r45s"),events=[];
    const result=await runPlan(planned,identity,{
        vacant:async entry=>events.push("vacant "+entry.journey),
        start:async entry=>{events.push("start "+entry.journey);return entry.journey==="crop-escape"?1:0;},
        receipt:async entry=>{events.push("receipt "+entry.journey);return {
            terminal:{pass:true},
            before:identity,
            after:entry.journey==="png-strict"?{...identity,sha256:"d".repeat(64)}:identity,
        };},
    });
    assert.equal(result.pass,false);
    assert.deepEqual(result.groups.filter(entry=>!entry.pass).map(entry=>entry.journey),["crop-escape","png-strict"]);
    assert.deepEqual(events.slice(0,planned.length),names.map(name=>"vacant "+name));
    assert.deepEqual(events.slice(-2),["start page-label-carry","receipt page-label-carry"]);
});

test("existing output or missing receipt cannot be used as evidence",async()=>{
    const planned=makePlan("r45s");
    const start=async()=>{throw new Error("browser should not run");};
    await assert.rejects(runPlan(planned,identity,{vacant:async entry=>{if(entry.journey==="named-figure")throw Error("existing");}, start}),/existing/);
    const result=await runPlan(planned.slice(0,1),identity,{vacant:async()=>{},start:async()=>0,receipt:async()=>{throw Error("missing terminal");}});
    assert.equal(result.pass,false);
    assert.match(result.groups[0].reason,/missing terminal/);
});

test("sealed supplemental result can be reread independently of optional timing",async()=>{
    const checks=JSON.parse(await readFile(new URL("./supplemental-revalidation-cases.json",import.meta.url),"utf8"));
    const request={release:"rel46",site:"out46",prefix:"r46s"};
    const plan=makePlan(request.prefix),terminalSha="d".repeat(64);
    const sql=new DatabaseSync(":memory:");
    try {
        const expected=sql.prepare("SELECT ? AND ? AND ? AS pass");
        for(const row of checks){
            const record={schema:"semio.pdf.pages-supplemental-acceptance/v1",...request,pass:true,
                siteSha256:identity.sha256,componentSha256:identity.component,captureSha256:identity.captureSha256,
                groups:plan.map(entry=>({journey:entry.journey,output:entry.output,pass:true,code:0,receiptSha256:terminalSha}))};
            if(row.change==="foreign-release")record.release="rel45";
            if(row.change==="foreign-component")record.componentSha256=terminalSha;
            if(row.change==="missing-group")record.groups.pop();
            if(row.change==="wrong-order")record.groups.reverse();
            if(row.change==="failed-group")record.groups[4].pass=false;
            if(row.change==="failed-status")record.groups[4].code=3;
            const read=async entry=>({terminal:{pass:row.change!=="changed-terminal"||entry.output!==plan[2].output},
                receiptSha256:row.change==="changed-hash"?"f".repeat(64):terminalSha,before:identity,
                after:row.change==="changed-seal"?{...identity,sha256:terminalSha}:identity});
            const goodRequest=!["foreign-release","foreign-component"].includes(row.change);
            const goodGroups=!["missing-group","wrong-order","failed-group","failed-status"].includes(row.change);
            const goodReceipt=!["changed-terminal","changed-hash","changed-seal"].includes(row.change);
            assert.equal(Boolean(expected.get(+goodRequest,+goodGroups,+goodReceipt).pass),row.pass,row.change);
            const work=verifySupplemental(request,identity,record,read);
            if(row.pass)assert.equal((await work).groups.length,names.length);
            else await assert.rejects(work,/supplemental/iu,row.change);
        }
    } finally { sql.close(); }
});
