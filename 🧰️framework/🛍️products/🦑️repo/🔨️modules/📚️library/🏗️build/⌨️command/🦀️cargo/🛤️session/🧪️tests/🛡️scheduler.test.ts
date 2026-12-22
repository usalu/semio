import {expect,test} from "bun:test";
import rows from "./scheduler.json" with {type:"json"};

/** 🛡️ Independent reference of `scheduler::prepare`: the vectors are read by the Rust law and by this one.
 * @see ../🛡️scheduler/🦀️.rs */
const reference=(row:(typeof rows)[number])=>{
 if(!row.managed&&row.held===null)return{result:"unmanaged",wrapperCalls:0,startCalls:0,serves:null};
 if(row.wrapper!=="ok")return{result:"wrapper",wrapperCalls:1,startCalls:0,serves:row.held};
 if(row.held!==null&&(!row.managed||row.held===row.booking))return{result:"managed",wrapperCalls:1,startCalls:0,serves:row.held};
 const started=row.start==="ok";
 return{result:started?"managed":"broker",wrapperCalls:1,startCalls:1,serves:started?row.booking:null};
};

test("a compiler broker serves the booking it was started for",()=>{
 for(const row of rows){
  const{result,wrapperCalls,startCalls,serves}=row;
  expect({name:row.name,...reference(row)}).toEqual({name:row.name,result,wrapperCalls,startCalls,serves});
 }
});
