/** ⏳️ Cancellation identity validation agrees with the neutral schema without losing integer precision. */
import {expect,test} from "vitest";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/🔣️.json";
import {decodeOperationCancellation,operationProgressText,cancellationResultLane,operationCancellationTargetAdmitted} from "../🟦️.ts";
import identitySchema from "../🧬️schema/🔣️.json";
import targetSchema from "../🧬️schema/🎯️target.json";
import percentageSchema from "../🧬️schema/📶️percentage.json";
/** 🪪️ The cancellation identity `🧬️schema/🔣️.json` admits. */
type OperationCancellationArgsV1={readonly operationId:string;readonly generation:string};
/** 🏁️ The terminal outcome `🧬️schema/🏁️terminal.json` admits. */
type CancellationOutcomeV1={readonly userRequested:boolean;readonly workerFault:boolean;readonly lane:"terminal"|"fault"};
const validateIdentity=new Ajv().compile<OperationCancellationArgsV1>(identitySchema);
for(const row of fixture.cases)test("Operation cancellation: "+row.name,()=>{
  expect(validateIdentity(row.args)).toBe(row.valid);
  const decoded=decodeOperationCancellation(row.args);expect(decoded!==null).toBe(row.valid);
  if(validateIdentity(row.args)){
    const {operationId,generation}=row.args;
    expect(decoded).toEqual({operationId:Buffer.from(operationId,"hex").readBigUInt64BE(),generation:Buffer.from(generation,"hex").readBigUInt64BE()});
  }
});
for(const locale of ["en","de"] as const)for(const count of fixture.counts)test(`Operation progress ${locale} ${count}`,()=>{
  const units=new Intl.NumberFormat(locale,{useGrouping:false}).format(BigInt(count)),labels=fixture.labels[locale];
  expect(operationProgressText(locale,BigInt(count),null,false)).toBe(`${labels.working} · ${labels.units}: ${units}`);
  expect(operationProgressText(locale,BigInt(count),null,true)).toBe(`${labels.cancelling} · ${labels.units}: ${units}`);
});

const validatePercentage=new Ajv().compile(percentageSchema);
for(const locale of ["en","de"] as const)for(const row of fixture.percentages)test(`Operation percentage ${locale} ${row.completed}/${row.total}`,()=>{
  if(!validatePercentage(row))throw new Error(JSON.stringify(validatePercentage.errors));
  const labels=fixture.labels[locale],completed=BigInt(row.completed),total=BigInt(row.total);
  for(const cancelling of [false,true]){
    const state=cancelling?labels.cancelling:labels.working;
    const units=`${state} · ${labels.units}: ${row.completed}`;
    expect(operationProgressText(locale,completed,total,cancelling)).toBe(row.percent===null?units:`${state} · ${row.percent} %`);
  }
});

import outcomeSchema from "../🧬️schema/🏁️terminal.json";
const validateOutcome=new Ajv().compile<CancellationOutcomeV1>(outcomeSchema);
for(const row of fixture.cancellationOutcomes)test(`Cancellation outcome user=${row.userRequested} fault=${row.workerFault}`,()=>{
  if(!validateOutcome(row))throw new Error(JSON.stringify(validateOutcome.errors));
  expect(cancellationResultLane(row.userRequested,row.workerFault)).toBe(row.lane);
  expect(validateOutcome({...row,lane:row.lane==="fault"?"terminal":"fault"})).toBe(false);
});
const validateTarget=new Ajv().compile(targetSchema);
for(const row of fixture.cancellationTargets)test(`Cancellation target ${row.name}`,()=>{
  if(!validateTarget(row))throw new Error(JSON.stringify(validateTarget.errors));
  expect(operationCancellationTargetAdmitted(row.present,row.terminal,row.cancellable)).toBe(row.admitted);
});
