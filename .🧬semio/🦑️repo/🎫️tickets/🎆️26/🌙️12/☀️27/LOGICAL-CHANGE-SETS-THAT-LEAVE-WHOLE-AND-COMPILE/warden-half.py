"""🧩️ Builds two stages from m08's saved texts: warden-uncovered-stage (the function the live test imports) and gate-uncovered-stage (the gate uses it, behaviour changes, needs a word)."""
import sqlite3,os,zlib,json,hashlib,re
L=os.path.expanduser("~/.local/share/semio/");R="/Users/ueli/Documents/semio/";d=sqlite3.connect("file:"+L+"m08-unsent.sqlite?mode=ro",uri=True);H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/";W=H+"🛡️warden/🟦️.ts";G=H+"🎫️gate/🟦️.ts"
old=zlib.decompress(d.execute("select t.z from files f join texts t on t.sha256=f.sha256 where path=?",(W,)).fetchone()[0]).decode()
def cut(a):i=old.index(a);return old[i:old.index("\n}\n",i)+4]
fun=cut("/** 🛡️ Holds monitored work under host pressure");fmt=cut("/** 🗣️ Explains why host pressure");live=lambda p:open(R+p,encoding="utf8").read()
def once(t,a,b):assert t.count(a)==1,(t.count(a),a[:80]);return t.replace(a,b)
def stage(name,title,F,after=[]):
    D=L+name+"-stage/"
    for p,t in F.items():q=D+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t)
    json.dump({"version":1,"id":name,"lane":"agent","title":title,"after":after,"bases":{p:hashlib.sha256(live(p).encode()).hexdigest() for p in F},"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(name,len(F))
w=once(live(W),"/** 🚧️ Whether new work waits for the warden",fun+"/** 🚧️ Whether new work waits for the warden");w=once(w," return nowMs-atMs<=staleMilliseconds;"," return Number.isSafeInteger(atMs)&&nowMs>=atMs&&nowMs-atMs<=staleMilliseconds;");w=once(w,"older than `staleMilliseconds` it is ignored, as if no Warden ran.","older than `staleMilliseconds` or dated in the future it is ignored, as if no Warden ran.")
stage("warden-uncovered","The function warden-admission.test.ts imports: pressure without a fresh enforcing warden",{W:w})
w=once(w,"/** 🗣️ The line of a command that waits because the warden holds",fmt+"/** 🗣️ The line of a command that waits because the warden holds")
g=live(G);g=once(g,"formatHostWardenHoldersV1,hostWardenHoldsV1,type","formatHostWardenHoldersV1,formatHostWardenUncoveredPressureV1,hostWardenHoldsV1,hostWardenUncoveredPressureV1,type")
i=g.index("/** 🚧️ The state of the host warden when it holds the request back");j=g.index("\n}\n",i)+3
g=g[:i]+'''/** 🚧️ What holds the request back at the warden: `state`, its fresh publication when that says hold (the level is not calm and the request is heavy), and `uncovered`, the host pressure when no fresh enforcing warden covers it. A state that cannot be read counts as none. */
function heldByWardenV1(read:()=>HostWardenStateV1|null,request:HostRequestV1,now:()=>number,pressure:HostSampleV1["pressure"]):Readonly<{state:HostWardenStateV1|null;uncovered:"warn"|"critical"|undefined}>{
 let state:HostWardenStateV1|null=null;
 try{state=read();}catch{}
 const nowMs=now(),need=request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes;
 return {state:state!==null&&hostWardenHoldsV1(HOST_WARDEN_POLICY_V1,state,need,nowMs,request.operation)?state:null,uncovered:hostWardenUncoveredPressureV1(HOST_WARDEN_POLICY_V1,state,need,nowMs,pressure,request.operation)};
}
'''+g[j:]
g=once(g,"const held=wardenState===undefined?null:heldByWardenV1(wardenState,request,now());\n   if(held!==null){","const warden=wardenState===undefined?{state:null,uncovered:undefined}:heldByWardenV1(wardenState,request,now,host.pressure),held=warden.state;\n   if(held!==null||warden.uncovered!==undefined){")
g=once(g,'''     const notice=hostWaitNoticeV1(noticed,{reason:"warden",blockers:held.level+":"+JSON.stringify(held.trigger??null),pastDeadline:false,nowMs:lastProgress});
     if(notice!=="none"){write(formatHostWardenHoldV1(language,request.operation,held));noticed={reason:"warden",blockers:held.level+":"+JSON.stringify(held.trigger??null),''','''     const blockers=warden.uncovered===undefined?held!.level+":"+JSON.stringify(held!.trigger??null):"uncovered:"+warden.uncovered,notice=hostWaitNoticeV1(noticed,{reason:"warden",blockers,pastDeadline:false,nowMs:lastProgress});
     if(notice!=="none"){write(warden.uncovered===undefined?formatHostWardenHoldV1(language,request.operation,held!):formatHostWardenUncoveredPressureV1(language,request.operation,warden.uncovered));noticed={reason:"warden",blockers,''')
g=once(g,'''if(options.warden!==undefined&&heldByWardenV1(options.warden,request,at)!==null)return {admit:false,reason:"pressure-warn"};''','''if(options.warden!==undefined){
  const warden=heldByWardenV1(options.warden,request,now,sample.pressure);
  if(warden.uncovered!==undefined||warden.state!==null)return {admit:false,reason:warden.uncovered==="critical"?"pressure-critical":"pressure-warn"};
 }''')
g=once(g,'import {isAbsolute,join} from "node:path";','import {isAbsolute,join,resolve} from "node:path";')
g=once(g,'const wardenModule=options.directory===undefined?await import("../🛡️warden/🔁️loop/🟦️.ts").catch(()=>undefined):undefined;\n if(wardenModule!==undefined)try{wardenModule.ensureHostWardenV1();}catch{}\n const wardenState=options.warden??(wardenModule===undefined?undefined:()=>wardenModule.readHostWardenStateV1());','const machineDirectory=options.directory===undefined||resolve(options.directory)===resolve(hostCapacityDirectoryV1(environment)),wardenModule=machineDirectory?await import("../🛡️warden/🔁️loop/🟦️.ts").catch(()=>undefined):undefined;\n if(wardenModule!==undefined&&options.directory===undefined)try{wardenModule.ensureHostWardenV1();}catch{}\n const wardenState=options.warden??(machineDirectory?()=>wardenModule?.readHostWardenStateV1(hostCapacityDirectoryV1(environment))??null:undefined);')
stage("gate-uncovered","HELD, do not land: waits until g1-m06 and g1-m12 have an enforcing guard (main session, 30 December). The gate lets heavy work wait under pressure without an enforcing warden, as the native gate does",{W:w,G:g},["warden-uncovered"])
