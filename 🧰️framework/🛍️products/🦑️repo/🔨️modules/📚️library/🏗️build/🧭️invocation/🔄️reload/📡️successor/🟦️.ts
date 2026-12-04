/** 🔐️ Follow only a verified published implementation whose answering host names the same checkout and state. */
export async function verifiedHostSuccessorV1({current,identity,checked,status}:Readonly<{current:string;identity:Readonly<{root:string;state:string}>;checked:()=>Promise<Readonly<{implementation:string;blocked?:string}>>;status:(implementation:string)=>Promise<Readonly<{implementation?:string;identity?:Readonly<{implementation?:string;root?:string;state?:string}>}>|undefined>}>):Promise<string>{
 try{
  const found=await checked(),next=found.implementation;
  if(found.blocked||!/^[0-9a-f]{64}$/u.test(next)||next===current)return current;
  const answer=await status(next),other=answer?.identity;
  return answer?.implementation===next&&other?.implementation===next&&other.root===identity.root&&other.state===identity.state?next:current;
 }catch{return current;}
}

/** 🧭️ Prefer a verified promoted service; otherwise keep the original live startup identity. */
export async function startupHostImplementationV1({current,verified,liveIdentity}:Readonly<{current:string;verified:()=>Promise<string>;liveIdentity:()=>string}>):Promise<string>{
 const next=await verified();return next===current?liveIdentity():next;
}
