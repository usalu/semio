#!/usr/bin/env python3
"""🧫️ Adds the `gitBlobs` and `ancestorPuts` vectors to the tiers fixture of the shared worktree. Every git blob id is named by `git hash-object` / `git rev-parse` (read-only git), every content id by `hashlib.sha256` over the bytes git returns; the three incident replays are the blobs of 2026-12-14."""
import hashlib,json,os,subprocess,sys
ROOT=os.path.abspath(os.path.join(os.path.dirname(__file__),*[".."]*7))
PATH=os.path.join(ROOT,"🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🎣️tiers","🧪️tests","🧫️fixtures","🔣️.json")
INCIDENT=[("snapshot","01324745f808","🧰️framework/🔨️modules/🚪️io/💾️binary/📸️snapshot/🦀️.rs"),("base64","4061a9d158ad","🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs"),("interaction","c2477fa4da59","🧰️framework/🔨️modules/📡️replication/📡️wire/🕹️interaction/🦀️.rs")]
TEXTS=[("empty",""),("one line","hello\n"),("no newline","semio"),("umlauts and emoji","Grüße 🧬️\n"),("nul byte","a\u0000b\n"),("crlf lines","one\r\ntwo\r\n")]

def git(*args,stdin=None):
    return subprocess.run(["git",*args],cwd=ROOT,input=stdin,capture_output=True,check=True).stdout

def history(path):
    out=git("log","--format=%H","--raw","--no-abbrev","--no-renames","HEAD","--",":(literal)"+path).decode()
    blobs=[]
    for line in out.splitlines():
        if line.startswith(":"):
            for blob in line.split()[2:4]:
                if blob!="0"*40 and blob not in blobs: blobs.append(blob)
    return blobs

fixture=json.load(open(PATH,encoding="utf8"))
fixture["gitBlobs"]=[{"name":name,"text":text,"blob":git("hash-object","--stdin",stdin=text.encode()).decode().strip()} for name,text in TEXTS]
rows=[]
for name,commit,path in INCIDENT:
    old=git("cat-file","blob",f"{commit}:{path}");new=git("cat-file","blob",f"HEAD:{path}")
    blob=git("rev-parse",f"{commit}:{path}").decode().strip()
    ancestors=history(path)
    if blob not in ancestors or hashlib.sha256(old).hexdigest()==hashlib.sha256(new).hexdigest(): sys.exit("incident blob not an older ancestor: "+path)
    head=hashlib.sha256(new).hexdigest();sha=hashlib.sha256(old).hexdigest()
    base={"snapshot":None,"base64":hashlib.sha256(b"a stale tree\n").hexdigest(),"interaction":None}[name]
    rows.append({"name":f"the {name} blob of {commit} replayed over newer content on 2026-12-14 is held","head":head,"sha256":sha,"base":base,"blob":blob,"ancestors":ancestors,"reassert":False,"verdict":"hold"})
snap=rows[0]
rows+=[
    {**snap,"name":"the same committed ancestor restored with an explicit reassert applies","reassert":True,"verdict":"apply"},
    {**snap,"name":"a committed ancestor written on the head itself (a deliberate revert) applies","base":snap["head"],"verdict":"apply"},
    {**snap,"name":"a put of the content the replica already holds applies","sha256":snap["head"],"verdict":"apply"},
    {**snap,"name":"a put whose blob no scanned commit held (new work) applies","blob":hashlib.sha1(b"blob 4\x00new\n").hexdigest(),"verdict":"apply"},
    {**snap,"name":"a path without committed history applies","ancestors":[],"verdict":"apply"},
    {**snap,"name":"a committed ancestor on an unknown base that is not the head is held","base":hashlib.sha256(b"unknown\n").hexdigest(),"verdict":"hold"},
]
fixture["ancestorPuts"]=rows
open(PATH,"w",encoding="utf8").write(json.dumps(fixture,ensure_ascii=False,indent=1)+"\n")
print(len(fixture["gitBlobs"]),"blobs",len(rows),"ancestor cases")
