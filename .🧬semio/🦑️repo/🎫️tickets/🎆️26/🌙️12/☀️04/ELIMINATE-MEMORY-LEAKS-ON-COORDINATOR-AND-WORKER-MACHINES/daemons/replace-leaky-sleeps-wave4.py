"""💤️ Fourth wave: swaps the twelve leaky sleeps found by `sweep-leaky-sleeps.py` for `sleepUnlessAborted`, keeping each helper's rejection (the abort reason or its own error) where callers rely on it; fails closed when a text is not found exactly once or an import does not resolve."""
import os,sys
ROOT=sys.argv[1];F="🧰️framework/";L=F+"🛍️products/🦑️repo/🔨️modules/📚️library/";O=F+"🛍️products/💻️os/🔨️modules/"
ENTRY=os.path.join(ROOT,F+"🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts")
FACADE=F+"📦️packages/🟦️typescript/⏳️async/🟦️.ts"
PACKAGE='import { sleepUnlessAborted } from "@semio-tech/framework/async";'
EDITS={
 O+"🏪️store/👷️worker/📌️document-check-in/🟦️.ts":(PACKAGE,[("""function waitForDocumentCheckIn(operation: DocumentCheckInOperationV1, ms: number): Promise<void> {
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, ms);
    operation.abort.signal.addEventListener("abort", () => {
      clearTimeout(timer);
      resolve();
    }, { once: true });
  });
}""","""function waitForDocumentCheckIn(operation: DocumentCheckInOperationV1, ms: number): Promise<void> {
  return sleepUnlessAborted(ms, operation.abort.signal);
}""")]),
 O+"🏪️store/👷️worker/📇️space-artifact-creation/🟦️.ts":(PACKAGE,[("""function waitForSpaceArtifactCreationPoll(operation: SpaceArtifactCreationOperationV1): Promise<void> {
  const delayMs = spaceArtifactCreationPollDelayV1(operation.polls);
  operation.polls += 1;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(resolve, delayMs);
    operation.abort.signal.addEventListener("abort", () => {
      clearTimeout(timer);
      reject(new Error("space artifact creation: cancelled"));
    }, { once: true });
  });
}""","""async function waitForSpaceArtifactCreationPoll(operation: SpaceArtifactCreationOperationV1): Promise<void> {
  const delayMs = spaceArtifactCreationPollDelayV1(operation.polls);
  operation.polls += 1;
  await sleepUnlessAborted(delayMs, operation.abort.signal);
  if (operation.abort.signal.aborted) throw new Error("space artifact creation: cancelled");
}""")]),
 L+"⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts":(None,[('await new Promise<void>(accept=>{const timer=setTimeout(accept,policy.capacityPollMilliseconds);control.signal.addEventListener("abort",()=>{clearTimeout(timer);accept();},{once:true});});','await sleepUnlessAborted(policy.capacityPollMilliseconds,control.signal);')]),
 F+"🔨️modules/🏃️process/🔒️leases/🪟️windows/🟦️.ts":(None,[(' sleep:(milliseconds,signal)=>new Promise<void>((accept,reject)=>{if(signal?.aborted){reject(signal.reason);return;}const timer=setTimeout(accept,milliseconds);signal?.addEventListener("abort",()=>{clearTimeout(timer);reject(signal.reason);},{once:true});}),',' sleep:async(milliseconds,signal)=>{await sleepUnlessAborted(milliseconds,signal);signal?.throwIfAborted();},')]),
 L+"🏗️build/🚉️land/🪟️overlay/🟦️.ts":(None,[("""export const landPauseV1=(milliseconds:number,signal?:AbortSignal):Promise<void>=>new Promise((finish,fail)=>{
 if(signal?.aborted){fail(new Error("aborted"));return;}
 const timer=setTimeout(finish,milliseconds);
 signal?.addEventListener("abort",()=>{clearTimeout(timer);fail(new Error("aborted"));},{once:true});
});""","""export const landPauseV1=async(milliseconds:number,signal?:AbortSignal):Promise<void>=>{
 await sleepUnlessAborted(milliseconds,signal);
 if(signal?.aborted)throw new Error("aborted");
};""")]),
 L+"🏗️build/🧹️cache-gc/⌨️command/🟦️.ts":(None,[('sleep:(milliseconds:number)=>new Promise<void>((done,fail)=>{const timer=setTimeout(done,milliseconds);signal.addEventListener("abort",()=>{clearTimeout(timer);fail(signal.reason);},{once:true});}),','sleep:async(milliseconds:number)=>{await sleepUnlessAborted(milliseconds,signal);signal.throwIfAborted();},')]),
 L+"🏗️build/📐️conformance/🏃️runner/🟦️.ts":(None,[('const sleep=(milliseconds:number,signal:AbortSignal)=>new Promise<void>(accept=>{const timer=setTimeout(accept,milliseconds);signal.addEventListener("abort",()=>{clearTimeout(timer);accept();},{once:true});});','const sleep=sleepUnlessAborted;')]),
 L+"🏗️build/🧰️tool-setup/📈️step-progress/🟦️.ts":(None,[('wait=ports.wait??((milliseconds,signal)=>new Promise<void>((done,fail)=>{const timer=setTimeout(done,milliseconds);signal.addEventListener("abort",()=>{clearTimeout(timer);fail(signal.reason);},{once:true});}));','wait=ports.wait??(async(milliseconds,signal)=>{await sleepUnlessAborted(milliseconds,signal);signal.throwIfAborted();});')]),
 F+"🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🟦️.ts":(None,[('await new Promise<void>((accept,reject)=>{const timer=setTimeout(accept,backoffMilliseconds),abort=()=>{clearTimeout(timer);reject(signal.reason);};signal.addEventListener("abort",abort,{once:true});});','await sleepUnlessAborted(backoffMilliseconds,signal);signal.throwIfAborted();')]),
 "🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📤️downloads/🖼️raster/🟦️.ts":(None,[("""const wait = (ms: number, signal?: AbortSignal): Promise<void> =>
  new Promise((resolve, reject) => {
    const timer = setTimeout(resolve, Math.max(0, ms));
    signal?.addEventListener("abort", () => {
      clearTimeout(timer);
      reject(new DOMException("Export cancelled", "AbortError"));
    }, { once: true });
  });""","""const wait = async (ms: number, signal?: AbortSignal): Promise<void> => {
  await sleepUnlessAborted(Math.max(0, ms), signal);
  if (signal?.aborted) throw new DOMException("Export cancelled", "AbortError");
};""")]),
 L+"🧪️testing/🧮️matrix/🟦️.ts":(None,[('const sleep=(ms:number,signal:AbortSignal)=>new Promise<void>((resolve,reject)=>{const timer=setTimeout(resolve,ms);signal.addEventListener("abort",()=>{clearTimeout(timer);reject(signal.reason);},{once:true});});','const sleep=async(ms:number,signal:AbortSignal):Promise<void>=>{await sleepUnlessAborted(ms,signal);signal.throwIfAborted();};')]),
 O+"🧑‍💻dev/🧪️testing/🧭️journeys/🟦️.ts":(None,[('const sleep = (ms: number, signal: AbortSignal) => new Promise<void>((resolve, reject) => { const timer = setTimeout(resolve, ms); signal.addEventListener("abort", () => { clearTimeout(timer); reject(signal.reason); }, { once: true }); });','const sleep = async (ms: number, signal: AbortSignal): Promise<void> => { await sleepUnlessAborted(ms, signal); signal.throwIfAborted(); };')]),
}
def add_import(path,text,line):
    if line is None:
        rel=os.path.relpath(ENTRY,os.path.dirname(path)).replace(os.sep,"/")
        if not os.path.isfile(os.path.join(os.path.dirname(path),rel)):sys.exit(f"import does not resolve from {path}")
        line=f'import {{sleepUnlessAborted}} from "{rel}";'
    if line in text:return text
    lines=text.split("\n");imports=[i for i,l in enumerate(lines[:80]) if l.startswith("import")]
    if imports:
        at=imports[-1]
        if not lines[at].rstrip().endswith(";"):sys.exit(f"import block of {path} does not end on a statement")
    else:
        at=next((i for i,l in enumerate(lines[:20]) if l.strip()=="*/"),None)
        if at is None:sys.exit(f"no import block nor docstring end in {path}")
    lines.insert(at+1,line);return "\n".join(lines)
plans={}
for relative,(line,pairs) in EDITS.items():
    path=os.path.join(ROOT,relative);text=open(path,encoding="utf8").read()
    for old,new in pairs:
        if text.count(old)!=1:sys.exit(f"{relative}: expected one match of {old[:70]!r}, found {text.count(old)}")
        text=text.replace(old,new)
    plans[path]=add_import(path,text,line)
facade=os.path.join(ROOT,FACADE);ftext=open(facade,encoding="utf8").read()
anchor='export { latestWins } from "@semio-tech/framework-async/latest-wins";\n'
export='export { sleepUnlessAborted } from "@semio-tech/framework-async/event-wait";\n'
if export not in ftext:
    if ftext.count(anchor)!=1:sys.exit("facade anchor missing")
    plans[facade]=ftext.replace(anchor,anchor+export)
for path,text in plans.items():open(path,"w",encoding="utf8").write(text);print("ok",os.path.relpath(path,ROOT))
