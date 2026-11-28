import sys,re,json,os,shutil,hashlib
ROOT="/Users/ueli/Documents/semio/"
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
STAGE="/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H173/stage/"
def adopt(rel):
    d=STAGE+"tree/"+B+rel
    if not os.path.exists(d):
        os.makedirs(os.path.dirname(d),exist_ok=True);shutil.copy(ROOT+B+rel,d)
        j=json.load(open(STAGE+"stage.json"));j["bases"][B+rel]=hashlib.sha256(open(ROOT+B+rel,"rb").read()).hexdigest()
        json.dump(j,open(STAGE+"stage.json","w"),indent=1,ensure_ascii=False)
    return d
def edit(rel,pairs):
    p=adopt(rel);s=open(p,encoding="utf8").read()
    for a,b in pairs:
        if s.count(a)!=1:sys.exit(f"anchor x{s.count(a)} in {rel}: {a[:80]}")
        s=s.replace(a,b)
    open(p,"w",encoding="utf8").write(s)
SC="🌐️remote-execution/🛰️sidecar/"
edit(SC+"🧬️schema/🔣️.json",[
 ('"drainMaximumMilliseconds": 360000, "drainPollMilliseconds": 5000}\n','"drainMaximumMilliseconds": 360000, "drainPollMilliseconds": 5000},\n        "scope": {\n          "own": {\n            "cache": ["/🌐️remote-cache/", "/🗄️cas/", "/🛰️sidecar/"],\n            "agent": ["/🌐️remote-execution/"], "scheduler": ["/🌐️remote-execution/"], "graph": ["/🌐️remote-execution/"], "pool": ["/🌐️remote-execution/"], "ready": ["/🌐️remote-execution/"], "spool": ["/🌐️remote-execution/"]\n          },\n          "foreign": {\n            "default": {"quietMilliseconds": 900000, "maximumDeferralMilliseconds": 3600000, "minimumIntervalMilliseconds": 3600000},\n            "cache": {"quietMilliseconds": 1800000, "maximumDeferralMilliseconds": 10800000, "minimumIntervalMilliseconds": 10800000}\n          }\n        }\n'),
])
p=STAGE+"tree/"+B+SC+"🧬️schema/🔣️.json";s=open(p,encoding="utf8").read()
s,n=re.subn(r'("cache": \{"quietMilliseconds": 300000, "maximumDeferralMilliseconds": 600000, "serveDeferralMilliseconds": 0, "minimumIntervalMilliseconds": 900000)\}',r'\1, "handoverMilliseconds": 1800000}',s)
assert n==1
s=s.replace('"description": "H80 reload rule for every role: a role runs the code of its own closure','"description": "H173 scope: the files of a role\'s closure under its `scope.own` fragments are its own code and follow the H80 rule; every other file of the closure is foreign (a library it merely imports) and follows `scope.foreign` (the role\'s entry, else `default`): a restart for foreign files only waits for the longer quiet period and maximum deferral, so a hand-over (the cache role: 30 min handover deadline for a successor that loads its complete index first) happens a few times a day instead of 35. H80 reload rule for every role: a role runs the code of its own closure',1)
open(p,"w",encoding="utf8").write(s);json.loads(s)
edit(SC+"🧮️closure/🟦️.ts",[
 ('export type SidecarClosureV1=Readonly<{files:ReadonlyMap<string,string>;digest:string}>;','export type SidecarClosureV1=Readonly<{files:ReadonlyMap<string,string>;digest:string;ownDigest:string}>;'),
 ('options:Readonly<{exclude?:(path:string)=>boolean}>={}):Readonly<{baseline:string;closure()','options:Readonly<{exclude?:(path:string)=>boolean;own?:(path:string)=>boolean}>={}):Readonly<{baseline:string;ownBaseline:string;closure()'),
 ('  const lines=[...files].filter(([path])=>!sidecarClosureIgnoredV1(path)).map(([path,sha256])=>`${(path.startsWith(root)?path.slice(root.length):path).replaceAll("\\\\","/")} ${sha256}`).sort();\n  return {files,digest:createHash("sha256").update(lines.join("\\n")).digest("hex")};',
  '  const rows=[...files].filter(([path])=>!sidecarClosureIgnoredV1(path)).map(([path,sha256])=>[path,`${(path.startsWith(root)?path.slice(root.length):path).replaceAll("\\\\","/")} ${sha256}`] as const),hash=(lines:readonly string[]):string=>createHash("sha256").update([...lines].sort().join("\\n")).digest("hex");\n  return {files,digest:hash(rows.map(([,line])=>line)),ownDigest:options.own===undefined?hash(rows.map(([,line])=>line)):hash(rows.filter(([path])=>options.own!(path)).map(([,line])=>line))};'),
 ('return Object.freeze({baseline:first.digest,closure:build,','return Object.freeze({baseline:first.digest,ownBaseline:first.ownDigest,closure:build,'),
])
