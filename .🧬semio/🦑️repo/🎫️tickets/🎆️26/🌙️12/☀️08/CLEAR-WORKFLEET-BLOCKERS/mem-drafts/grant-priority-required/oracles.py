"""Gives the grant rows of the four Python oracles below `host-capacity/🧪️tests` (lend, grow, upgrade-grow, upgrade) their explicit `priority` (the lent stand-in its request's, every other `interactive`, as no row names `command`), strips `trace` from the lend expectations like its TypeScript test, points the upgrade-grow oracle at the upgrade oracle that exists, and then regenerates the four stored corpora with the oracles themselves (order: upgrade, lend, grow, upgrade-grow). `--dry` writes nothing."""
import os,subprocess,sys
ARGS=[a for a in sys.argv[1:] if not a.startswith("--")]
ROOT=ARGS[0] if ARGS else "/Users/ueli/Documents/semio"
T=ROOT.rstrip("/")+"/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/"
DRY="--dry" in sys.argv
ORACLES=["🔼️upgrade","🤲️lend","🌱️grow","🌱️upgrade-grow"]
def oracle(name):return T+name+"/🐍️oracle/🐍️.py"
def rows(text):
    lines=text.split("\n");n=0
    for i,line in enumerate(lines):
        if '"admittedAtMs":' in line and '"operation":' in line and '"reservedMegabytes":' in line and line.count('"pid":')==1 and '"priority"' not in line and "{" in line:
            name='w["request"]["priority"]' if 'w["request"]["operation"]' in line else '"interactive"'
            lines[i]=line.replace('"pid":','"priority":%s,"pid":'%name,1);n+=1
    return "\n".join(lines),n
def swap(text,old,new):
    if new in text:return text
    assert text.count(old)==1,old
    return text.replace(old,new)
for name in ORACLES:
    path=oracle(name);text=open(path,encoding="utf-8").read();text,n=rows(text)
    if name=="🤲️lend":
        text=swap(text,'def evaluate(policy,host,ledger,queue,now):\n','def bare(result):return {**result,"decisions":[{key:value for key,value in row.items() if key!="trace"} for row in result["decisions"]]}\n\ndef evaluate(policy,host,ledger,queue,now):\n')
        text=swap(text,'"expect":upgrade.evaluate(policy,host,view_ledger,rest,now)}','"expect":bare(upgrade.evaluate(policy,host,view_ledger,rest,now))}')
        text=swap(text,'"expect":{**result,"decisions":decisions+result["decisions"]}}','"expect":bare({**result,"decisions":decisions+result["decisions"]})}')
    if name=="🌱️upgrade-grow":text=swap(text,'os.path.join(HERE,"..","..","🐍️oracle","🐍️.py")','os.path.join(HERE,"..","..","🔼️upgrade","🐍️oracle","🐍️.py")')
    print(n,"rows",name)
    if not DRY:open(path,"w",encoding="utf-8").write(text)
if not DRY:
    for name in ORACLES:print(subprocess.run(["python3",oracle(name)],capture_output=True,text=True,check=True).stdout.strip()[:120])
