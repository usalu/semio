#!/usr/bin/env python3
"""🎭️ land-dry.py <stage> [--flag=reason]...: the landing tool of the coordinating session (apply-stage.py) as a dry run, before the hold is lifted: every STOP of it (protected files, files of the new sync program, contract files, Rust of repo, unsent edits, imports that lead nowhere) shows while the stage is still held. Only its first question, whether the stage is held, is left out, since that is what is decided afterwards. It never writes: `--write` is refused here, and without it the tool ends before its first write. Flags with reasons that the coordinating session has given stand in the stage's own `"landingFlags"`. Exit 0: it would land.
@see clear-for-landing.sh"""
import glob,json,os,subprocess,sys
ROOT=os.path.expanduser("~/Documents/semio")
ASK="/FAST-LANDINGS-AND-TESTS/held.py',_n]).returncode:"
def dry(text):
    """✂️ The tool's text without its question about the hold; refuses a text it does not know."""
    lines=text.split("\n");hit=[i for i,l in enumerate(lines) if ASK in l and l.startswith("if _n and ")]
    end=[i for i,l in enumerate(lines) if l.startswith("if '--write' not in sys.argv:") and "sys.exit(0)" in l]
    if len(hit)!=1 or len(end)!=1 or any("open(" in l and ("'w'" in l or "'a'" in l or "'wb'" in l) for l in lines[:end[0]]) or any(w in l for l in lines[:end[0]] for w in ("os.replace","os.remove","os.unlink","shutil.","os.makedirs","os.rename")):raise SystemExit("the landing tool has changed, read it again before this dry run is believed")
    return "\n".join(l for i,l in enumerate(lines[:end[0]+1]) if i!=hit[0])
def test():
    good="a=1\nif _n and run(['x"+ASK+"print('STOP')\nb=2\nif '--write' not in sys.argv:print('dry');sys.exit(0)\nopen(p,'w')"
    assert dry(good)=="a=1\nb=2\nif '--write' not in sys.argv:print('dry');sys.exit(0)"
    for bad in (good.replace("b=2","open(p,'w')"),good.replace("b=2","os.replace(a,b)"),good.replace("held.py","other.py"),good.replace("'--write'","'--go'")):
        try:dry(bad)
        except SystemExit:continue
        raise AssertionError(bad)
    print("all good")
if __name__=="__main__":
    if sys.argv[1:]==["test"]:test();sys.exit()
    if not sys.argv[1:] or any("--write" in a or "--resume" in a for a in sys.argv):sys.exit("usage: land-dry.py <stage> [--flag=reason]..., never with --write")
    tool=glob.glob(ROOT+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE*/apply-stage.py");n=sys.argv[1];flags=json.load(open(os.path.expanduser(f"~/.local/share/semio/{n}/stage.json"),encoding="utf8")).get("landingFlags",[])
    assert len(tool)==1 and not any("--write" in f or "--resume" in f for f in flags)
    sys.exit(subprocess.run([sys.executable,"-I","-c",dry(open(tool[0],encoding="utf8").read()),n,*flags,*sys.argv[2:]],cwd=ROOT).returncode)
