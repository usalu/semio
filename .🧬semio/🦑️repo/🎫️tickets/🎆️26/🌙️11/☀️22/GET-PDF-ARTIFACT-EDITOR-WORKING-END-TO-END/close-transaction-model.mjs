/** Detached specification model; no ShellHost integration. */
export function modelClose(owner, initiallySaved, events) {
  let live={...owner}, capture=null, phase="idle", outcome="pending", program="original", attachment="original";
  let sealed=false, blank=false, saved=initiallySaved, other="unchanged", cleanup="none";
  const same=()=>Object.keys(owner).every(key=>JSON.stringify(live[key])===JSON.stringify(capture[key]));
  const end=reason=>{phase="idle";capture=null;sealed=false;outcome=reason;};
  for(const event of events) {
    if(event==="cleanup-fail"){if(cleanup!=="pending")throw Error("cleanup");continue}
    if(event==="cleanup-ok"){if(cleanup!=="pending")throw Error("cleanup");cleanup="complete";sealed=false;continue}
    if(event==="other-change"){other="updated";continue}
    if(event==="replace"){live={...live,handle:"handle-B",client:"client-B",document:"document-B"};program=attachment="successor";continue}
    if(event==="revision-change"){live={...live,revision:"cd".repeat(32)};continue}
    if(event.endsWith("-change")){const key=event.slice(0,-7);live={...live,[key]:key==="instance"?8:key==="scope"?{space:"space-B",document:"document-A"}:"other-"+key};continue}
    if(event==="start"){if(phase==="idle"&&outcome==="pending"){capture={...live};phase="quiesce"}continue}
    if(event==="abort"){if(phase!=="idle")end("aborted");continue}
    if(phase==="idle")throw Error("event outside active close: "+event);
    if(!same()){end("stale");continue}
    switch(event) {
      case "quiesce": if(phase!=="quiesce")throw Error("phase");sealed=true;phase="inspect";break;
      case "inspect": if(phase!=="inspect")throw Error("phase");phase=saved?"prepare":"flush";break;
      case "flush-ok": if(phase!=="flush")throw Error("phase");saved=true;phase="prepare";break;
      case "flush-fail": if(phase!=="flush")throw Error("phase");phase="decision";break;
      case "keep": if(phase!=="decision")throw Error("phase");end("kept");break;
      case "discard": if(phase!=="decision")throw Error("phase");phase="prepare";break;
      case "prepare-ok": if(phase!=="prepare")throw Error("phase");phase="ready";break;
      case "prepare-fail": if(phase!=="prepare")throw Error("phase");end("failed");break;
      case "publish-fail": if(phase!=="ready")throw Error("phase");end("failed");break;
      case "commit": if(phase!=="ready"||!sealed)throw Error("phase");program=attachment="none";blank=true;cleanup="pending";phase="idle";outcome="closed";break;
      default: throw Error("unknown event: "+event);
    }
    if(program!==attachment)throw Error("partial publication");
  }
  return {outcome,program,attachment,other,blank,saved,active:phase!=="idle",sealed,cleanup};
}
