#!/usr/bin/env python3
"""Lane SV: applies the supervisor-level graceful restart channel atomically.
usage: apply-sv.py --module <shared-worktree dir> [--check]
All anchors are verified first (each must occur exactly once, or the edit is already in); every file is written to a temporary name and renamed only when all edits are ready. Idempotent."""
import argparse, json, os, sys
here = os.path.dirname(os.path.abspath(__file__))
def piece(name): return open(os.path.join(here, name), encoding="utf8").read()
parser = argparse.ArgumentParser(); parser.add_argument("--module", required=True); parser.add_argument("--check", action="store_true"); args = parser.parse_args()
M = args.module
SUP = os.path.join(M, "🔁️replica", "🛟️supervisor")
edits = {}  # path -> list of (old, new, marker)
def edit(path, old, new, marker): edits.setdefault(path, []).append((old, new, marker))

ts = os.path.join(SUP, "🟦️.ts")
edit(ts, 'const restartFile=(root:string):string=>join(bootDirectory(root),"loop-blocked-restart.json");\n', 'const restartFile=(root:string):string=>join(bootDirectory(root),"loop-blocked-restart.json");\n', "SKIP")
edit(ts, '/** ⏱️ Reads the limits from the environment. */', piece("ts-block.txt") + '/** ⏱️ Reads the limits from the environment. */', "const directedFile=")
edit(ts, 'let ready=false,waiting=false,stopping=false,finished=false,killed="",termTimer:ReturnType<typeof setTimeout>|undefined;',
 'let ready=false,waiting=false,stopping=false,finished=false,killed="",termTimer:ReturnType<typeof setTimeout>|undefined;\n  let directed:DirectiveV1|undefined,directing=false,directedAt=0,chain:Promise<void>=Promise.resolve();const refusedSeen=new Set<string>();', "let directed:DirectiveV1")
edit(ts, '''  const stop=():void=>{
   if(stopping||finished)return;
   stopping=true;
   try{proc.kill("SIGTERM");}catch{}
   termTimer=setTimeout(()=>{kill("did not stop within the grace period");},limits.graceMs);
  };
''', '''  const halt=(graceMs:number):void=>{
   if(stopping||finished)return;
   stopping=true;
   try{proc.kill("SIGTERM");}catch{}
   termTimer=setTimeout(()=>{kill("did not stop within the grace period");},graceMs);
  };
  const stop=():void=>{halt(limits.graceMs);};
  const publish=(outcome:DirectedOutcomeV1):Promise<void>=>chain=chain.then(()=>publishDirected(root,outcome,limits.storeMs));
  const outcomeOf=(directive:DirectiveV1,state:"stopping"|"refused",exitCode:number|null,forced:boolean):DirectedOutcomeV1=>({version:1,originId:directive.originId,sequence:directive.sequence,by:directive.by,state,classification:"directed-restart",pid:process.pid,atMs:Date.now(),exitCode,forced,reason:directive.reason,message:directedMessageV1(state,directive.sequence,directive.by)});
  const begin=(directive:DirectiveV1):void=>{
   if(stopping||finished)return;
   try{writeAtomic(handledFile(root),JSON.stringify({version:1,sequence:directive.sequence}));}catch{return;}
   directed=directive;
   void publish(outcomeOf(directive,"stopping",null,false));
   notice(`Directed restart ${directive.sequence} of ${directive.by}: stopping the daemon, it is respawned (not a watchdog kill) / Angewiesener Neustart ${directive.sequence} von ${directive.by}: der Daemon wird beendet und neu gestartet (kein Wächter-Abschuss)`);
   halt(directive.drainMs??limits.graceMs);
  };
''', "const halt=")
edit(ts, '   if(!ready&&!waiting&&now-startedAt>limits.readyMs&&!stopping)kill(',
'''   if(!stopping&&!directing&&now-directedAt>=directivePollMs(environment)){
    directedAt=now;directing=true;
    void readDirective(root,limits.storeMs).then(found=>{
     if(found===undefined||stopping)return;
     if(found.verdict.kind==="due")begin(found.verdict.directive);
     else if(found.verdict.kind==="refused"&&!refusedSeen.has(found.digest)){refusedSeen.add(found.digest);void publish({version:1,originId:originOf(root)?.originId??"unknown",sequence:found.sequence,by:found.by,state:"refused",classification:"refused-directive",pid:process.pid,atMs:Date.now(),exitCode:null,forced:false,reason:found.verdict.why,message:directedMessageV1("refused",found.sequence,found.by,found.verdict.why)});}
    }).catch(()=>{}).finally(()=>{directing=false;});
   }
   if(!ready&&!waiting&&now-startedAt>limits.readyMs&&!stopping)kill(''', "directivePollMs(environment)")
edit(ts, '   if(stopping)return end({kind:"exit",code:killed===""?code??0:status});',
'''   if(stopping&&directed!==undefined){void publish(outcomeOf(directed,"stopping",code,killed!=="")).finally(()=>{end({kind:"exit",code:75});});return;}
   if(stopping)return end({kind:"exit",code:killed===""?code??0:status});''', "if(stopping&&directed!==undefined)")
edit(ts, ' void reclaimIndexLock(root,module,signal,notice);\n', ' void reclaimIndexLock(root,module,signal,notice);\n void confirmDirected(root,limits.storeMs);\n', "void confirmDirected(")

# generic apply
plan = {}
for path, items in edits.items():
    text = open(path, encoding="utf8").read(); new = text
    for old, rep, marker in items:
        if marker == "SKIP": continue
        if marker in new: continue
        if new.count(old) != 1: sys.exit(f"anchor not unique/found ({new.count(old)}): {path}: {old[:70]!r}")
        new = new.replace(old, rep)
    if new != text: plan[path] = new
# extra files (json-aware and test files)
exec(open(os.path.join(here, "apply-more.py"), encoding="utf8").read())
plan = {p: x for p, x in plan.items() if not os.path.exists(p) or x != open(p, encoding="utf8").read()}
if args.check: print("check ok:", [os.path.relpath(p, M) for p in plan]); sys.exit(0)
tmp = []
try:
    for path, text in plan.items():
        t = f"{path}.sv-{os.getpid()}.tmp"; open(t, "w", encoding="utf8").write(text); tmp.append((t, path))
    for t, path in tmp: os.replace(t, path)
except BaseException:
    for t, _ in tmp:
        if os.path.exists(t): os.remove(t)
    raise
print("applied:", [os.path.relpath(p, M) for p in plan])
