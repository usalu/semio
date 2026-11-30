import {expect,test} from "bun:test";
import corpus from "../🧫️fixtures/🔣️.json" with {type:"json"};
import {summarizeFleetV1,validateFleetFactsV1,validateFleetReportV1,type FleetFactsV1,type FleetLanguageV1} from "../../🟦️.ts";

const GB=2**30,base=(corpus.cases as unknown as {facts:FleetFactsV1}[])[0]!.facts;
const store=(used:number,free:number,holder?:{kind:string;label:string;bytes:number})=>({...base,cas:{root:"/h/.cache/semio/cas",reserve:{reserveBytes:74*GB,freeBytes:free*GB},capBytes:256*GB,effectiveCapBytes:100*GB,highWatermarkBytes:90*GB,lowWatermarkBytes:75*GB,incrementBytes:2*GB,leases:{leased:3,expired:0,leasedBytes:GB,expiredBytes:0},lastCollection:{atMs:base.atMs-60000,bytes:used*GB},...holder?{holder}:{}}}) as FleetFactsV1;
const ids=(facts:FleetFactsV1,language:FleetLanguageV1="en")=>summarizeFleetV1(facts,language).findings.filter(row=>row.id.startsWith("cas-"));
const incident={kind:"unreferenced",label:"nobody",bytes:38*GB};

test("a store that is well inside its cap and far above its reserve has no finding",()=>{expect(ids(store(40,200,incident))).toEqual([]);});

test("a store within the margin of its cap is near, with the largest holder named in both languages",()=>{
 const [en]=ids(store(96,200,incident)),[de]=ids(store(96,200,incident),"de");
 expect(en).toMatchObject({id:"cas-near-cap",severity:"warn",subject:"host-store"});
 expect(en!.text).toContain("96.0 GiB");
 expect(en!.text).toContain("unreferenced nobody with 38.0 GiB");
 expect(de!.text).toContain("größter Halter unreferenced nobody mit 38.0 GiB");
});

test("a partition within the margin above its reserve is near, one below its reserve is over (an alert)",()=>{
 expect(ids(store(40,76,incident)).map(row=>[row.id,row.severity])).toEqual([["cas-near-cap","warn"]]);
 expect(ids(store(40,73,incident)).map(row=>[row.id,row.severity])).toEqual([["cas-over-cap","alert"]]);
 expect(ids(store(101,200,incident)).map(row=>row.id)).toEqual(["cas-over-cap"]);
});

test("without a census the finding still reports the store and says the holder is unknown; the report and the facts satisfy the closed schema",()=>{
 const facts=store(96,200),[row]=ids(facts);
 expect(row!.text).toContain("largest holder ? with ? GiB");
 expect(validateFleetFactsV1(facts)).toEqual([]);
 expect(validateFleetReportV1(summarizeFleetV1(store(96,200,incident),"en"))).toEqual([]);
 expect((summarizeFleetV1(store(96,200,incident),"en").cas as {holder:unknown}).holder).toEqual(incident);
});
