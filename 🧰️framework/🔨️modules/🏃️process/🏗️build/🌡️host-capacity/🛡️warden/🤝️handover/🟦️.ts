/** 🤝️ Checks the exact live child receipt against the lock owner and current source observation. */
export function acceptWardenReadyV1(value:unknown,expected:Readonly<{pid:number;parent:number;start:string;code:string;live:boolean;now:number;deadline:number}>):boolean{
 if(typeof value!=="object"||value===null||Array.isArray(value))return false;
 const row=value as Record<string,unknown>,keys=Object.keys(row).sort();
 return keys.join(",")==="code,kind,parent,pid,start"&&row.kind==="warden-ready-v1"&&Number.isInteger(row.pid)&&Number(row.pid)>0&&Number.isInteger(row.parent)&&Number(row.parent)>0&&typeof row.start==="string"&&row.start.length>0&&typeof row.code==="string"&&/^[0-9a-f]{16}$/u.test(row.code)&&row.pid===expected.pid&&row.parent===expected.parent&&row.start===expected.start&&row.code===expected.code&&expected.live&&expected.now<expected.deadline;
}

export type WardenOwnerV1=Readonly<{pid:number;start:string}>;
export type WardenOfferPortV1=Readonly<{pid:number;live:()=>boolean;send:(message:unknown,done:(error:Error|null)=>void)=>void;disconnect:()=>void}>;
export type WardenOfferV1=ReturnType<typeof createWardenOfferV1>;
/** 🧷️ Keeps a receipt tied to its exact child and original lock until the bounded release is delivered. */
export function createWardenOfferV1(port:WardenOfferPortV1,owner:WardenOwnerV1,code:string,deadline:number){
 let receipt:unknown,phase:"waiting"|"sending"|"sent"|"failed"="waiting";
 return {
  receive(value:unknown){if(phase==="waiting")receipt=value;},
  valid(lock:unknown,current:string,now:number){const row=lock as Partial<WardenOwnerV1>|null;return phase!=="failed"&&row!==null&&typeof row==="object"&&row.pid===owner.pid&&row.start===owner.start&&current===code&&port.live()&&now<deadline;},
  eligible(lock:unknown,current:string,now:number){return this.valid(lock,current,now)&&acceptWardenReadyV1(receipt,{pid:port.pid,parent:owner.pid,start:owner.start,code,live:port.live(),now,deadline});},
  release(){if(phase!=="waiting")return;phase="sending";try{port.send({kind:"warden-release-v1"},error=>{if(phase==="sending")phase=error?"failed":"sent";});}catch{phase="failed";}},
  state(){return phase;},
  cancel(){phase="failed";try{port.disconnect();}catch{}},
 };
}
