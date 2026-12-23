import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import vectors from "../🧪️vectors.json" with {type:"json"};
import {createImplementationFlightV1} from "../🟦️.ts";

type Event=Readonly<{ask?:string;fresh?:boolean;cancel?:number;proof?:boolean;promotion?:boolean}>;
const settle=async():Promise<void>=>{for(let turn=0;turn<20;turn++)await Promise.resolve();};

/** 🧫️ A flight whose proof and promotion are answered by the test. */
function world(){
 const counts={proofs:0,promotions:0},ends:string[]=[];
 let proof:(exact:boolean)=>void=()=>{},promotion:(ready:boolean)=>void=()=>{},now=0;
 const port=createImplementationFlightV1({now:()=>++now,
  prove:()=>{counts.proofs++;return new Promise(answer=>{proof=exact=>answer(exact?{exact}:{exact,reason:"source",detail:"a.ts"});});},
  promote:()=>{counts.promotions++;return new Promise(answer=>{promotion=ready=>answer({ready,detail:ready?"":"blocked"});});}});
 port.subscribe(end=>ends.push(`${end.cut}:${end.ready?"ready":"failed"}`));
 return{port,counts,ends,proof:(exact:boolean)=>proof(exact),promotion:(ready:boolean)=>promotion(ready)};
}

test("every vector gives the runs, answers and observations of the vectors and of the Python model",async()=>{
 const model=spawnSync("python3",["-I",join(import.meta.dir,"..","🐍️.py"),join(import.meta.dir,"..","🧪️vectors.json")],{encoding:"utf8"});
 expect(model.status,model.stderr).toBe(0);
 const expected=JSON.parse(model.stdout) as unknown[];
 for(const[index,row] of vectors.cases.entries()){
  const flight=world(),served:Record<string,string>={},controls:AbortController[]=[];
  let at=0;
  for(const[number,event] of (row.events as readonly Event[]).entries()){
   at=number;
   if(event.ask!==undefined){
    const control=new AbortController();controls[number]=control;
    void flight.port.promote(event.ask,control.signal,event.fresh).then(answer=>{served[String(number)]=`${answer.ready?"ready":"failed"}@${at}`;},()=>{served[String(number)]=`cancelled@${at}`;});
   }else if(event.cancel!==undefined)controls[event.cancel]!.abort();
   else if(event.proof!==undefined)flight.proof(event.proof);
   else flight.promotion(event.promotion!);
   await settle();
  }
  const got={proofs:flight.counts.proofs,promotions:flight.counts.promotions,served,ends:flight.ends,observe:Object.fromEntries(Object.keys(row.want.observe).map(cut=>[cut,flight.port.observe(cut)?.state??"none"]))};
  expect(got,row.name).toEqual(row.want as never);
  expect(expected[index],row.name).toEqual(row.want);
 }
});
