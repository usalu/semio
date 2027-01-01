"""🪜️ Renews the bases of `board-in-small-files-stage` against live (only where live still is the text the stage was made from) and cuts it into two stages: step 1 adds what nobody uses yet, step 2 switches over. Writes stages only, never live. Usage: board-steps.py"""
import hashlib,json,os,shutil,sys
H=os.path.expanduser("~/.local/share/semio/");N="board-in-small-files";L=os.path.abspath(__file__).split("/.🧬semio/")[0]+"/"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/"
FIRST={B+x for x in("🧬️schema/🔣️.json","🛡️replay/🟦️.ts","🧱️segments/🧪️vectors.json","🧱️segments/🐍️.py")}
whole=json.load(open(f"{H}{N}-stage/stage.json",encoding="utf8"));live=lambda p:hashlib.sha256(open(L+p,"rb").read()).hexdigest() if os.path.exists(L+p) else None
moved=[p for p,b in whole["bases"].items() if live(p)!=b]
if moved:print("live moved on, join first:",*moved,sep="\n  ");sys.exit(1)
for step,title,paths in((1,"The blocker board learns the size of its parts and two new warnings, used by nobody yet",FIRST),(2,"The blocker board switches to parts of at most 32 KB; lands only together with a repo release and the 20 moved files",set(whole["bases"])-FIRST)):
    S=f"{H}{N}-landing-{step}-stage";shutil.rmtree(S,ignore_errors=True)
    for p in sorted(paths):
        os.makedirs(os.path.dirname(f"{S}/tree/{p}"),exist_ok=True);shutil.copyfile(f"{H}{N}-stage/tree/{p}",f"{S}/tree/{p}")
    json.dump({**whole,"id":f"{N}-landing-{step}-stage","title":title,"bases":{p:whole["bases"][p] for p in sorted(paths)},**({"after":[f"{N}-landing-1-stage"]} if step==2 else {})},open(S+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(step,len(paths),"files")
