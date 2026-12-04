"""💤️ Second wave: swaps the seven remaining leaky sleeps in the build library for `sleepUnlessAborted` by exact text, adds its import, fails closed when any text is not found exactly once."""
import os,sys
FRAMEWORK=sys.argv[1]
TARGET=os.path.join(FRAMEWORK,"🔨️modules","⏳️async","📦️packages","🟦️typescript","🔔️event-wait","🟦️.ts")
B="🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
EDITS={
 B+"💓️renewal/🟦️.ts":[('sleep=options.sleep??((milliseconds:number,signal:AbortSignal)=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);signal.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});}));','sleep=options.sleep??sleepUnlessAborted;')],
 B+"🚧️limits/👁️watch/🟦️.ts":[('sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);ports.signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});}));','sleep=ports.sleep??(milliseconds=>sleepUnlessAborted(milliseconds,ports.signal));')],
 B+"🏥️compile-health/🏃️round/🟦️.ts":[('const sleeper=(signal?:AbortSignal)=>(milliseconds:number):Promise<void>=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});});','const sleeper=(signal?:AbortSignal)=>(milliseconds:number):Promise<void>=>sleepUnlessAborted(milliseconds,signal);')],
 B+"💥️broken/🏃️sweep/🟦️.ts":[('sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);ports.signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});}));','sleep=ports.sleep??(milliseconds=>sleepUnlessAborted(milliseconds,ports.signal));')],
 B+"🧺️fleet-collect/⌨️command/🟦️.ts":[('const sleepV1=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise(done=>{const timer=setTimeout(done,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});});\n',''),('sleep:ports.sleep??sleepV1,','sleep:ports.sleep??sleepUnlessAborted,')],
 B+"🌡️host-capacity/💽️disk/🟦️.ts":[('sleep:input.watermark?.sleep??((milliseconds,signal)=>new Promise<void>(done=>{if(signal?.aborted)return done();const timer=setTimeout(done,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});})),','sleep:input.watermark?.sleep??sleepUnlessAborted,')],
 B+"🔧️tools/🐙️semio/🌐️remote/🟦️.ts":[(' const pause=(milliseconds:number,signal?:AbortSignal)=>new Promise<void>(done=>{const timer=setTimeout(done,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);done();},{once:true});});\n',''),('await pause(','await sleepUnlessAborted(')],
}
def add_import(path,text):
    rel=os.path.relpath(TARGET,os.path.dirname(path)).replace(os.sep,"/")
    line=f'import {{sleepUnlessAborted}} from "{rel}";'
    if line in text:return text
    lines=text.split("\n");last=max(i for i,l in enumerate(lines[:80]) if l.startswith("import"))
    if not lines[last].rstrip().endswith(";"):sys.exit(f"import block of {path} does not end on a statement")
    lines.insert(last+1,line);return "\n".join(lines)
plans={}
for relative,pairs in EDITS.items():
    path=os.path.join(FRAMEWORK,relative);text=open(path,encoding="utf8").read()
    for old,new in pairs:
        if text.count(old)!=1:sys.exit(f"{relative}: expected one match of {old[:60]!r}, found {text.count(old)}")
        text=text.replace(old,new)
    plans[path]=add_import(path,text)
for path,text in plans.items():open(path,"w",encoding="utf8").write(text);print("ok",os.path.relpath(path,FRAMEWORK))
