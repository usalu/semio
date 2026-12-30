type PhysicalOwnerV1={verify():void;close():void;};
type WriterLeaseV1={run<T>(mutate:(verify:()=>void)=>Promise<T>):Promise<T>;check():void;close():void;};

/** 🔐 Holds an already-acquired physical owner through the actual completion of a mutation. */
export function writerLifetimeV1(owner:PhysicalOwnerV1):WriterLeaseV1{
 let open=true,active=false,closed=false,closing=false,invalidated=false;
 const verifyIdentity=():void=>{
  if(invalidated)throw Error("Writer identity is invalid for this epoch");
  try{owner.verify();}catch(error){open=false;invalidated=true;throw error;}
 };
 const check=():void=>{
  if(!open)throw Error("Writer admission is closed for this epoch");
  verifyIdentity();
 };
 const release=():void=>{
  if(!closed&&!active){closed=true;owner.close();}
 };
 return Object.freeze({
  check,
  async run<T>(mutate:(verify:()=>void)=>Promise<T>):Promise<T>{
   if(active)throw Error("Another mutation is still running");
   check();
   active=true;
   try{const result=await mutate(check);verifyIdentity();return result;}
   finally{active=false;if(closing)release();}
  },
  close():void{open=false;closing=true;release();},
 });
}
