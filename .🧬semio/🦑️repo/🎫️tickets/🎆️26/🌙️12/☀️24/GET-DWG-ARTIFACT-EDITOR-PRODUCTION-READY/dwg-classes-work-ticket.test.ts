import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./dwg-classes-work-ticket.json" with {type:"json"};
const db=new Database(":memory:");
const oracle=db.query("SELECT 2 * (?1 + ?2) + 1 AS turns");
const cap=(i:number,m:number)=>2*(i+m)+1;
const transitions:Record<string,[string,string,number,number]>={
 "first-read":["first","opcode",1,0],"opcode-next":["opcode","offset",0,0],"offset-read":["offset","match",1,0],
 "match-out":["match","following",0,1],"following-literal":["following","literal",0,0],"literal-out":["literal","next",1,1],
 "next-read":["next","opcode",1,0],"opcode-complete":["opcode","complete",0,0],
};
function run(row:any){
 let state="first",remaining=cap(4,4),input=0,output=0,legacy=91;
 if(row.owner!=="a")return {result:"owner",legacy};
 for(const e of row.events){
  if(e==="cancel")return {result:"cancelled",legacy};
  if(e==="renew")return {result:"invalid",legacy};
  if(remaining--===0)return {result:"invariant",legacy};
  if(e==="read-fault")return {result:["first","offset","next"].includes(state)?"notice":"invalid",legacy};
  const item=transitions[e];if(!item||item[0]!==state)return {result:"invalid",legacy};
  input+=item[2];output+=item[3];if(input>4||output>4)return {result:"invalid",legacy};
  state=item[1];if(state==="complete")return {result:"complete",legacy};
 }
 return {result:"pending",legacy};
}
test("decoder ticket extent bound matches SQLite, including u32 maxima",()=>{
 for(const s of fixture.segments){expect(cap(s.encoded,s.maximum)).toBe(s.expected);expect((oracle.get(s.encoded,s.maximum) as any).turns).toBe(s.expected)}
});
test("owned ticket refuses replay, bad state and cancellation without consuming the legacy allowance",()=>{
 for(const row of fixture.scenarios)expect(run(row)).toEqual({result:row.result,legacy:91});
 db.close();
});
