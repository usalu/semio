import {join,relative,sep} from "node:path";
import {tryLockSessionV1,type IncrementalLockPortV1} from "../🌱️incremental/🟦️.ts";
import {holdProfileCompilersV1,profileLivePortV1,unitProfilesV1,type ProfileLivePortV1,type UnitProfileV1} from "../🧱️units/🟦️.ts";

/** 🔌️ What the compiler guard reads, replaceable by tests: the profiles of a store, the compiler lock probe and the lane liveness (marker or build lease). */
export type CompilerGuardPortsV1=Readonly<{profiles?:(store:string)=>readonly UnitProfileV1[];lock?:IncrementalLockPortV1;live?:(store:string)=>ProfileLivePortV1}>;

/** 🛡️ The profiles a compiler is active in right now, whoever launched it: a profile is active when Cargo's own build-directory lock is held (a native `cargo`, a test runner, `repo cargo`) or when its lane has a live holder (lane marker or build lease). Probed anew on every call, never cached, and every lock the probe takes is released at once. Every collector that removes anything below a store asks this one question before it removes, so no area, lane, target or image operation can take files from a running build. @see ../🧱️units/🟦️.ts */
export function activeCompilerProfilesV1(store:string,ports:CompilerGuardPortsV1={}):readonly UnitProfileV1[]{
 const profiles=(ports.profiles??unitProfilesV1)(store),live=(ports.live??profileLivePortV1)(store),lock=ports.lock??tryLockSessionV1,found:UnitProfileV1[]=[];
 for(const profile of profiles){
  if(live(profile)){found.push(profile);continue;}
  const probe=holdProfileCompilersV1(profile,lock);
  if(probe==="held")found.push(profile);else probe.release();
 }
 return found;
}

/** 🛡️ Whether any compiler is active anywhere below the store. */
export const compilersActiveV1=(store:string,ports:CompilerGuardPortsV1={}):boolean=>activeCompilerProfilesV1(store,ports).length>0;

/** 🛡️ Whether a compiler is active in a lane of the store (`u/l/<id>`). */
export function compilerActiveInLaneV1(store:string,lane:string,ports:CompilerGuardPortsV1={}):boolean{
 const root=join(store,"u","l",lane)+sep;
 return activeCompilerProfilesV1(store,ports).some(profile=>(profile.profileDirectory+sep).startsWith(root));
}

/** 🛡️ Whether a compiler is active in the profile that holds a path (a session, a unit, a temporary file below a profile directory). */
export function compilerActiveAboveV1(store:string,path:string,ports:CompilerGuardPortsV1={}):boolean{
 return activeCompilerProfilesV1(store,ports).some(profile=>{const inside=relative(profile.profileDirectory,path);return inside===""||!inside.startsWith("..")&&!inside.startsWith(sep);});
}
