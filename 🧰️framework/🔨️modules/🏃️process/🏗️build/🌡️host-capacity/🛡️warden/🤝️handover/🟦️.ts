import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const wire=schema.$defs,codePattern=new RegExp(wire.OwnerClaim.properties.code.pattern,"u");
const shaped=(value:unknown,keys:string):value is Record<string,unknown>=>typeof value==="object"&&value!==null&&Object.keys(value).sort().join(",")===keys;
const pid=(value:unknown):value is number=>typeof value==="number"&&Number.isSafeInteger(value)&&value>=wire.OwnerClaim.properties.parent.minimum;
const start=(value:unknown):value is string=>typeof value==="string"&&value.length>=wire.OwnerClaim.properties.start.minLength&&value.length<=wire.OwnerClaim.properties.start.maxLength;
export type WardenOwnerV1=Readonly<{pid:number;start:string}>;
type Claim=Readonly<{parent:number;start:string;code:string;deadline:number}>;
type Evidence=Readonly<{pid:number;parent:number;start:string;code:string}>;
type Phase="ready"|"armed";
const kind=(phase:Phase)=>phase==="ready"?wire.Ready.properties.kind.const:wire.Armed.properties.kind.const;
const armKind=wire.Arm.properties.kind.const;
type Expected=Evidence&Readonly<{live:boolean;now:number;deadline:number}>;

function acceptEvidence(value:unknown,expected:Expected,phase:Phase):boolean{
 return shaped(value,"code,kind,parent,pid,start")&&value.kind===kind(phase)&&pid(value.pid)&&pid(value.parent)&&start(value.start)&&
  typeof value.code==="string"&&codePattern.test(value.code)&&value.pid===expected.pid&&value.parent===expected.parent&&
  value.start===expected.start&&value.code===expected.code&&expected.live&&expected.now<expected.deadline;
}

/** 🤝️ Checks the exact live child receipt against the lock owner and current source observation. */
export function acceptWardenReadyV1(value:unknown,expected:Expected):boolean{return acceptEvidence(value,expected,"ready");}

export type WardenOfferPortV1=Readonly<{pid:number;live:()=>boolean;send:(message:unknown,done:(error:Error|null)=>void)=>void;disconnect:()=>void}>;
export type WardenOfferV1=ReturnType<typeof createWardenOfferV1>;

/** 🧷️ Keeps readiness and arming tied to the same live private channel, lock and source. */
export function createWardenOfferV1(port:WardenOfferPortV1,owner:WardenOwnerV1,code:string,deadline:number){
 let phase:"waiting"|"ready"|"sending"|"sent"|"failed"="waiting",delivered=false,armed=false;
 const markArmed=()=>{if(phase==="sending"&&delivered&&armed)phase="sent";};
 return {
  receive(value:unknown,now=0){
   const expected={pid:port.pid,parent:owner.pid,start:owner.start,code,live:port.live(),now,deadline};
   if(phase==="waiting"&&acceptEvidence(value,expected,"ready")){phase="ready";return true;}
   if(phase==="sending"&&!armed&&acceptEvidence(value,expected,"armed")){armed=true;markArmed();return true;}
   phase="failed";return false;
  },
  valid(lock:unknown,current:string,now:number){const row=lock as Partial<WardenOwnerV1>|null;return phase!=="failed"&&row!==null&&typeof row==="object"&&row.pid===owner.pid&&row.start===owner.start&&current===code&&port.live()&&now<deadline;},
  eligible(lock:unknown,current:string,now:number){return phase==="ready"&&this.valid(lock,current,now);},
  release(){
   if(phase!=="ready")return;
   phase="sending";
   try{port.send({kind:armKind,pid:port.pid,parent:owner.pid,start:owner.start,code},error=>{if(phase==="sending"){if(error)phase="failed";else{delivered=true;markArmed();}}});}
   catch{phase="failed";}
  },
  state(){return phase;},
  cancel(){phase="failed";try{port.disconnect();}catch{}},
 };
}

type SuccessorPort=Readonly<{
 pid:number;now:()=>number;parent:()=>number;startOf:(pid:number)=>string;birth:(pid:number)=>number|"gone"|"unknown";
 lock:()=>WardenOwnerV1|null|undefined;source:()=>string;
 waitArm:(ready:Evidence&Readonly<{kind:string}>,signal:AbortSignal)=>Promise<unknown>;
 sendArmed:(armed:Evidence&Readonly<{kind:string}>)=>boolean;
 sleep:(ms:number,signal:AbortSignal)=>Promise<void>;
}>;

/** 📬️ Adapts the inherited private Bun IPC connection to the successor handshake. */
export function wardenSuccessorChannelV1():Pick<SuccessorPort,"waitArm"|"sendArmed">{
 return {
  waitArm:(ready,signal)=>new Promise(resolve=>{
   const finish=(value:unknown)=>{process.off("message",finish);process.off("disconnect",closed);signal.removeEventListener("abort",closed);resolve(value);};
   const closed=()=>finish(undefined);
   if(signal.aborted||!process.connected||process.send===undefined){closed();return;}
   process.once("message",finish);
   process.once("disconnect",closed);
   signal.addEventListener("abort",closed,{once:true});
   try{process.send(ready);}catch{closed();}
  }),
  sendArmed:armed=>process.connected&&process.send?.(armed)===true,
 };
}

/** 🔐️ Waits outside the lock until the private parent arms this exact candidate and has actually gone. */
export async function awaitWardenSuccessorV1(input:string,maximumWait:number,ports:SuccessorPort,stop:AbortSignal):Promise<string|undefined>{
 if(input.length>512||stop.aborted)return;
 try{
  const value:unknown=JSON.parse(input),now=ports.now();
  if(!shaped(value,"code,deadline,parent,start")||!pid(value.parent)||!start(value.start)||
     typeof value.code!=="string"||!codePattern.test(value.code)||typeof value.deadline!=="number"||
     !Number.isSafeInteger(value.deadline)||value.deadline<=now||value.deadline>now+maximumWait)return;
  const claim=value as Claim,birth=ports.birth(claim.parent);
  if(typeof birth!=="number")return;
  const signal=AbortSignal.any([stop,AbortSignal.timeout(claim.deadline-now)]);
  const active=()=>!signal.aborted&&ports.now()<claim.deadline;
  const sameLock=()=>{const held=ports.lock();return held?.pid===claim.parent&&held.start===claim.start;};
  const owned=()=>active()&&ports.parent()===claim.parent&&ports.birth(claim.parent)===birth&&ports.startOf(claim.parent)===claim.start&&sameLock()&&ports.source()===claim.code;
  if(!owned())return;
  const evidence={pid:ports.pid,parent:claim.parent,start:claim.start,code:claim.code};
  const request=await ports.waitArm({kind:kind("ready"),...evidence},signal);
  if(!shaped(request,"code,kind,parent,pid,start")||request.kind!==armKind||
     request.pid!==evidence.pid||request.parent!==evidence.parent||request.start!==evidence.start||request.code!==evidence.code||
     !owned()||!ports.sendArmed({kind:kind("armed"),...evidence}))return;
  while(active()){
   const holder=ports.lock(),current=ports.birth(claim.parent);
   if(holder===undefined&&current==="gone")return ports.source()===claim.code?claim.code:undefined;
   if(holder===null||holder!==undefined&&(holder.pid!==claim.parent||holder.start!==claim.start)||
      typeof current==="number"&&current!==birth||current==="unknown")return;
   await ports.sleep(100,signal);
  }
 }catch{}
}
