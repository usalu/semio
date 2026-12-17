import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "../../../../../🧪️testing/📥️invocation/🟦️.ts";
import {createIssuedResourceControlV1} from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {nativeImageOwnedProbeRunnerV1} from "./🔭️probe.ts";
import rows from "./probe-cases.json" with {type:"json"};

declareBuildTestEnvelopeV1({owner:"test:native-image-probe",maximumElapsedMilliseconds:30000,capabilities:{artifacts:true}});

test("owned probe retains separate complete process evidence",()=>withBuildTestInvocationV1(async original=>{
 const control=createIssuedResourceControlV1(original,"native:probe-test",30000),run=nativeImageOwnedProbeRunnerV1(process.cwd(),control,{maximumBytes:65536,maximumLines:4096}),db=new Database(":memory:");
 try{for(const row of rows){
  const expected=db.query("SELECT ?1='' AND ((?2=1 AND ?3='') OR (?2=0 AND ?3='p123'||char(10)||'cworker'||char(10))) AS accepted").get(row.stderr,row.status,row.stdout) as {accepted:number};
  expect(Boolean(expected.accepted),row.id).toBe(row.accepted);
  const script=`process.stdout.write(${JSON.stringify(row.stdout)});process.stderr.write(${JSON.stringify(row.stderr)});process.exitCode=${row.status}`;
  const result=run(process.execPath,["-e",script],undefined,{acceptedStatuses:[0,1],holderCensus:true});
  if(row.accepted)expect(await result,row.id).toBe(row.stdout);else await expect(result,row.id).rejects.toThrow();
 }}finally{db.close();}
}));
