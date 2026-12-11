#!/usr/bin/env python3
"""Lane SV part 2: carries the directive channel and the self-refresh into the installed boot program (boot.mjs source 🟨️.mjs), bootVersionV1 12 -> 13.
usage: apply-boot.py --module <shared-worktree dir> [--check]; same atomic, anchor-verified, idempotent rules as apply-sv.py."""
import argparse, os, sys
here = os.path.dirname(os.path.abspath(__file__))
parser = argparse.ArgumentParser(); parser.add_argument("--module", required=True); parser.add_argument("--check", action="store_true"); args = parser.parse_args()
E = os.path.join(args.module, "🔁️replica", "🥾️entry")
plan = {}
def current(path): return plan[path] if path in plan else open(path, encoding="utf8").read()
def once(path, old, new, marker):
    text = current(path)
    if marker in text: return
    if text.count(old) != 1: sys.exit(f"anchor not unique/found ({text.count(old)}): {os.path.basename(path)}: {old[:80]!r}")
    plan[path] = text.replace(old, new)
mjs = os.path.join(E, "🟨️.mjs")
once(mjs, 'import {dirname,extname,join,posix,resolve,win32} from "node:path";', 'import {basename,dirname,extname,join,posix,resolve,win32} from "node:path";', "import {basename,")
once(mjs, "export const bootVersionV1=12;", "export const bootVersionV1=13;", "bootVersionV1=13")
once(mjs, "const restartFile=root=>join(root,", open(os.path.join(here, "mjs-block.txt"), encoding="utf8").read().lstrip("\n") + "const restartFile=root=>join(root,", "const directedFile=root")
once(mjs, 'killed="",termTimer,ownedBeat,ownedBeatAt=startedAt;', 'killed="",termTimer,ownedBeat,ownedBeatAt=startedAt;\n  let directed,directing=false,directedAt=0,refreshAt=startedAt,refreshing=false,chain=Promise.resolve();const refusedSeen=new Set();', "let directed,directing=false")
once(mjs, '''  const stop=()=>{
   if(stopping||finished)return;
   stopping=true;
   try{proc.kill("SIGTERM");}catch{}
   termTimer=setTimeout(()=>{kill("did not stop within the grace period");},limits.graceMs);
  };
''', '''  const halt=graceMs=>{
   if(stopping||finished)return;
   stopping=true;
   try{proc.kill("SIGTERM");}catch{}
   termTimer=setTimeout(()=>{kill("did not stop within the grace period");},graceMs);
  };
  const stop=()=>{halt(limits.graceMs);};
  const publish=outcome=>chain=chain.then(()=>publishDirected(root,outcome,limits.storeMs));
  const outcomeOf=(directive,state,exitCode,forced)=>({version:1,originId:directive.originId,sequence:directive.sequence,by:directive.by,state,classification:"directed-restart",pid:process.pid,atMs:Date.now(),exitCode,forced,reason:directive.reason,message:directedMessageV1(state,directive.sequence,directive.by)});
  const begin=directive=>{
   if(stopping||finished)return;
   try{writeAtomic(handledFile(root),JSON.stringify({version:1,sequence:directive.sequence}));}catch{return;}
   directed=directive;
   void publish(outcomeOf(directive,"stopping",null,false));
   say(`Directed restart ${directive.sequence} of ${directive.by}: stopping the daemon, the boot stage exits and is started again (not a watchdog kill) / Angewiesener Neustart ${directive.sequence} von ${directive.by}: der Daemon wird beendet, die Boot-Stufe endet und wird neu gestartet (kein Wächter-Abschuss)`);
   halt(directive.drainMs??limits.graceMs);
  };
''', "const halt=graceMs")
once(mjs, '   if(spec.native===undefined&&!stopping&&!finished&&upgradeV1(context)){', '''   if(!stopping&&!finished&&!directing&&now-directedAt>=envMs(environment,"SEMIO_FLEET_ENTRY_DIRECTIVE_MS",5000,50)){
    directedAt=now;directing=true;
    readDirective(root,limits.storeMs).then(found=>{
     if(found===undefined||stopping)return;
     if(found.verdict.kind==="due")begin(found.verdict.directive);
     else if(found.verdict.kind==="refused"&&!refusedSeen.has(found.digest)){refusedSeen.add(found.digest);void publish({version:1,originId:originOf(root)?.originId??"unknown",sequence:found.sequence,by:found.by,state:"refused",classification:"refused-directive",pid:process.pid,atMs:Date.now(),exitCode:null,forced:false,reason:found.verdict.why,message:directedMessageV1("refused",found.sequence,found.by,found.verdict.why)});}
    }).catch(()=>{}).finally(()=>{directing=false;});
   }
   if(!stopping&&!finished&&ready&&now-refreshAt>=envMs(environment,"SEMIO_FLEET_ENTRY_REFRESH_MS",60_000,50)){
    refreshAt=now;
    if(bootRefreshDueV1(context.entry)){refreshing=true;say("A newer boot program is installed: the daemon is stopped and this boot stage exits to be started again from it / Ein neueres Boot-Programm ist installiert: der Daemon wird beendet und diese Boot-Stufe endet, um daraus neu zu starten");stop();}
   }
   if(spec.native===undefined&&!stopping&&!finished&&upgradeV1(context)){''', "SEMIO_FLEET_ENTRY_DIRECTIVE_MS")
once(mjs, '   if(stopping)return end(switching?{kind:"reload"}:{kind:"exit",code:killed===""?code??0:status});', '''   if(stopping&&directed!==undefined){void publish(outcomeOf(directed,"stopping",code,killed!=="")).finally(()=>{end({kind:"exit",code:75});});return;}
   if(stopping&&refreshing)return end({kind:"exit",code:75});
   if(stopping)return end(switching?{kind:"reload"}:{kind:"exit",code:killed===""?code??0:status});''', "if(stopping&&directed!==undefined)")
once(mjs, " attachFixedImagesInBackgroundV1(context.worktree);\n const beat=", " attachFixedImagesInBackgroundV1(context.worktree);\n void confirmDirected(context.worktree,context.limits.storeMs);\n const beat=", "void confirmDirected(context.worktree")

tt = os.path.join(E, "🧪️tests", "🟦️.ts")
if "boot program judges an order file" not in current(tt):
    plan[tt] = current(tt).rstrip("\n") + "\n" + open(os.path.join(here, "boot-test.txt"), encoding="utf8").read()
plan = {p: x for p, x in plan.items() if x != open(p, encoding="utf8").read()}
if args.check: print("check ok:", [os.path.basename(p) for p in plan]); sys.exit(0)
tmp = []
try:
    for path, text in plan.items():
        t = f"{path}.sv-{os.getpid()}.tmp"; open(t, "w", encoding="utf8").write(text); tmp.append((t, path))
    for t, path in tmp: os.replace(t, path)
except BaseException:
    for t, _ in tmp:
        if os.path.exists(t): os.remove(t)
    raise
print("applied:", [os.path.basename(p) for p in plan])
