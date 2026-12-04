import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";

type Facts={physical:boolean;raw:number|undefined;predicted:number;margin:number;reason:string;level:string|undefined;socketOpen:boolean};
const notify=(facts:Facts,callback:()=>void):void=>{
 if(facts.physical&&facts.socketOpen&&facts.level==="calm"&&facts.reason==="available"&&facts.raw!==undefined&&Number.isSafeInteger(facts.raw)&&facts.raw>=0&&facts.raw-facts.margin<facts.predicted)try{callback();}catch{}
};
const retain=(state:{warm:boolean;root:string|undefined;live:boolean;valid:boolean},hold:()=>void):void=>{
 if(!state.warm||!state.root||!state.live)return;
 try{if(!state.valid)throw Error("custody");hold();}catch{}
};

test("physical refusal handoff agrees with a separate SQLite oracle and preserves the refusal",()=>{
 const db=new Database(":memory:");try{db.exec("create table cases(physical integer,raw integer,predicted integer,margin integer,reason text,level text,open integer,warm integer,root integer,live integer,valid integer)");
 const rows=[[1,4000,3072,2458,"available","calm",1,1,1,1,1],[1,null,3072,2458,"available","calm",1,1,1,1,1],[1,6000,3072,2458,"fits","calm",1,1,1,1,1],[1,4000,3072,2458,"warden","guard",1,1,1,1,1],[1,4000,3072,2458,"swap","calm",1,1,1,1,1],[0,4000,3072,2458,"available","calm",1,1,1,1,1],[1,4000,3072,2458,"available","calm",0,1,1,1,1],[1,4000,3072,2458,"available","calm",1,0,1,1,1],[1,4000,3072,2458,"available","calm",1,1,1,0,1],[1,4000,3072,2458,"available","calm",1,1,1,1,0],[1,4000,3072,2458,"available",null,1,1,1,1,1],[1,4000,3072,2458,"available","calm",1,1,0,1,1]];
 const insert=db.query("insert into cases values (?,?,?,?,?,?,?,?,?,?,?)");for(const row of rows)insert.run(...row);
 const expected=db.query("select (physical=1 and raw is not null and raw>=0 and raw-margin<predicted and reason='available' and level='calm' and open=1 and warm=1 and root=1 and live=1 and valid=1) as held from cases order by rowid").all() as {held:number|null}[];
 rows.forEach((r,i)=>{let calls=0;notify({physical:!!r[0],raw:r[1] as number|undefined??undefined,predicted:r[2] as number,margin:r[3] as number,reason:r[4] as string,level:r[5] as string|undefined??undefined,socketOpen:!!r[6]},()=>retain({warm:!!r[7],root:r[8]?"/owned":undefined,live:!!r[9],valid:!!r[10]},()=>{calls++;}));expect(calls).toBe(expected[i]!.held??0);});
 expect(()=>notify({physical:true,raw:1,predicted:2,margin:1,reason:"available",level:"calm",socketOpen:true},()=>{throw Error("unavailable");})).not.toThrow();
 }finally{db.close();}
});
