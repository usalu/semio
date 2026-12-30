const {isAbsolute,join}=require("node:path");
const {classifyCandidate}=require("./release-admission-retry.cjs");

const transitions=Object.freeze({
  new:["reserve"],"retry-ready":["reserve"],reserved:["preflight"],ready:["submit"],
  building:["build-failed","sealed"],accepting:["browser-ok","browser-failed"],
});
const allowed=(phase,event)=>(transitions[phase]??[]).includes(event);
const runPattern=/^\d{8}T\d{9}Z-\d+-[a-z0-9]{6}$/u;
const validNames=names=>names&&/^[a-z][a-z0-9-]{0,40}$/u.test(names.release??"")&&
  /^[a-z][a-z0-9-]{0,14}$/u.test(names.site??"")&&/^[a-z][a-z0-9-]{0,16}$/u.test(names.run??"")&&
  new Set([names.release,names.site,names.run]).size===3;

/** 🧭 Models one owned release retry; the caller must supply real exclusive custody and normal admission. */
function createRetryTransition({owner,context,classifier=classifyCandidate}) {
  if(typeof owner!=="string"||!owner||!isAbsolute(context?.stateDirectory??"")||!isAbsolute(context?.generated??"")||
     typeof classifier!=="function")throw Error("Invalid transition authority");
  const roots=Object.freeze({stateDirectory:context.stateDirectory,generated:context.generated});
  const used=new Set(),leases=new Set(),runIds=new Set();
  let phase="new",attempt,runId,reason;
  const authority=value=>{if(value!==owner)throw Error("Wrong owner");};
  const expect=(event)=>{if(!allowed(phase,event))throw Error("Invalid transition phase");};
  const stop=why=>{phase="stopped";reason=why;};
  return Object.freeze({
    view:()=>Object.freeze({phase,...attempt?{attempt:Object.freeze({...attempt})}:{},...runId?{runId}:{},...reason?{reason}:{}}),
    reserve(who,names,claim){
      authority(who);expect("reserve");
      if(!validNames(names))throw Error("Invalid candidate identity");
      if([names.release,names.site,names.run].some(name=>used.has(name)))throw Error("Candidate name already used");
      if(!claim||claim.owner!==owner||claim.exclusive!==true||typeof claim.lease!=="string"||!claim.lease||leases.has(claim.lease)||
         !claim.names||["release","site","run"].some(key=>claim.names[key]!==names[key]))throw Error("Invalid reservation");
      for(const name of [names.release,names.site,names.run])used.add(name);
      leases.add(claim.lease);attempt={release:names.release,site:names.site,run:names.run};runId=undefined;phase="reserved";
    },
    preflight(who,result){
      authority(who);expect("preflight");
      if(result==="waiting")return;
      if(result==="refused"){stop("preflight-refused");return;}
      if(result!=="admitted")throw Error("Invalid preflight");
      phase="ready";
    },
    submit(who,id){
      authority(who);expect("submit");
      if(!runPattern.test(id??""))throw Error("Invalid run identity");
      if(runIds.has(id))throw Error("Run identity already used");
      runIds.add(id);runId=id;phase="building";
    },
    async buildFailed(who,id){
      authority(who);expect("build-failed");
      if(id!==runId){stop("foreign-run");return;}
      phase="classifying";const active=runId;
      let decision;
      try{decision=await classifier({stateDirectory:roots.stateDirectory,generated:roots.generated,
        log:join(roots.generated,attempt.release+"-run.log"),release:attempt.release,site:attempt.site});}
      catch{if(phase==="classifying")stop("classification-error");return;}
      if(phase!=="classifying"||runId!==active)return;
      if(decision?.retryable===true&&decision.reason==="pre-compiler-memory-refusal"&&decision.id===active){
        phase="retry-ready";attempt=undefined;runId=undefined;return;
      }
      stop("not-retryable");
    },
    sealed(who,id){authority(who);expect("sealed");if(id!==runId){stop("foreign-run");return;}phase="accepting";},
    browser(who,id,result){
      authority(who);expect(result==="passed"?"browser-ok":"browser-failed");
      if(id!==runId){stop("foreign-run");return;}
      if(result==="passed"){phase="done";return;}
      if(result==="failed"){stop("browser-failed");return;}
      throw Error("Invalid browser result");
    },
    cancel(who){authority(who);if(phase==="done"||phase==="stopped")throw Error("Invalid transition phase");stop("cancelled");},
  });
}
module.exports={allowed,createRetryTransition};
