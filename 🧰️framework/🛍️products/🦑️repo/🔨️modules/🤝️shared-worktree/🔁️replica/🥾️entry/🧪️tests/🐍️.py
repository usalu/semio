#!/usr/bin/env python3
"""🐍️ Independent oracle of the shared worktree service entry rules. It shares no code with `../🟦️.ts` or `../🟨️.mjs`: it reads the same language-agnostic fixture, recomputes the install directory of every operating system, the sha256 vectors with hashlib, the update decision of every case from the rules (never a downgrade, a damaged installation is repaired, a failing self-test refuses), the static import rule of the trampoline guard, and the installed manifest of the boot program files with hashlib, the start watch verdict of the shim and its policy defaults; it validates the fixture with the third-party `jsonschema` library when it is installed.
usage: 🐍️.py            exit 0 when every vector agrees, 1 on any mismatch
Python 3.9 compatible (no match statements)."""
import hashlib,json,os,re,sys
HERE=os.path.dirname(os.path.abspath(__file__))
ENTRY=os.path.dirname(HERE)
FIXTURE=json.load(open(os.path.join(HERE,"🧫️fixtures","🔣️.json"),encoding="utf8"))
SCHEMA=json.load(open(os.path.join(ENTRY,"🧬️schema","🔣️.json"),encoding="utf8"))
failures=[]

def check(ok,message):
    if not ok: failures.append(message)

def directory(platform,home,env):
    if "SEMIO_FLEET_ENTRY_DIR" in env: return env["SEMIO_FLEET_ENTRY_DIR"]
    if platform=="win32": return (env.get("LOCALAPPDATA") or home+"\\AppData\\Local")+"\\semio\\fleet\\entry"
    if platform=="darwin": return home+"/Library/Application Support/semio/fleet/entry"
    return (env.get("XDG_DATA_HOME") or home+"/.local/share")+"/semio/fleet/entry"

def decide(case):
    installed=case["installed"]
    if installed is not None and installed>case["source"]: return "refused-downgrade"
    if installed==case["source"] and not case["damaged"]:
        return "current" if case["identical"] else "refused-same-version"
    if case["selfTestBroken"]: return "refused-selftest"
    return "installed"

IMPORT=re.compile(r"\bfrom\s*[\"']([^\"']+)[\"']|\bimport\s*\(\s*[\"']([^\"']+)[\"']|\bimport\s*[\"']([^\"']+)[\"']|\brequire\s*\(\s*[\"']([^\"']+)[\"']")

def static_ok(source):
    if len(source.encode("utf8"))>16*1024: return False
    for match in IMPORT.finditer(source):
        name=match.group(1) or match.group(2) or match.group(3) or match.group(4)
        dynamic=match.group(2) is not None
        if not name.startswith("node:") and not (dynamic and name.startswith("./")): return False
    return True

for case in FIXTURE["directories"]:
    check(directory(case["platform"],case["home"],case["env"])==case["expected"],"directory "+case["expected"])
for case in FIXTURE["hashes"]:
    check(hashlib.sha256(case["text"].encode("utf8")).hexdigest()==case["sha256"],"hash "+case["text"])
for case in FIXTURE["decisions"]:
    check(decide(case)==case["expected"],"decision "+case["name"])
for case in FIXTURE["guards"]:
    if case["admitted"]: check(static_ok(case["source"]),"guard "+case["name"]+" admitted but breaks the static rule")

def channel(case):
    if case["pinned"] is None: return ("idle","channel.pin-missing")
    if not case["complete"]: return ("idle","channel.incomplete")
    if case["snapshotBoot"] is None: return ("idle","channel.no-boot")
    if case["snapshotBoot"]<=case["installedBoot"]: return ("idle","channel.not-newer")
    if case["stateDigest"]==case["pinned"]:
        if case["attempts"]>=5: return ("stop","channel.exhausted")
        if case["nowMs"]<case["nextMs"]: return ("wait","channel.backoff")
    return ("install","channel.install")

for case in FIXTURE["channel"]:
    check(channel(case)==(case["expected"]["action"],case["expected"]["reason"]),"channel "+case["name"])
def pick(case):
    ok={row["digest"]:row for row in case["snapshots"] if row["complete"]}
    for pin in case["pins"]:
        if pin in ok: return pin
    if not ok: return None
    return sorted(ok.values(),key=lambda row:(-row["createdMs"],row["digest"]))[0]["digest"]

for case in FIXTURE["channelPick"]:
    check(pick(case)==case["expected"],"pick "+case["name"])
for case in FIXTURE["channelBackoff"]:
    check(min(60000*2**(case["attempts"]-1),3600000)==case["expectedMs"],"backoff %d"%case["attempts"])
dead=SCHEMA["definitions"]["DeadRecovery"]["const"]
def dead_recovery(case):
    if case["state"]!="recovering": return "keep"
    deadline=case["deadlineMs"] if case["deadlineMs"] is not None else case["atMs"]+dead["legacyDeadlineMilliseconds"]
    return "abandon" if case["nativeSealedRun"] or case["nowMs"]>=deadline+dead["graceMilliseconds"] else "keep"
for case in FIXTURE["deadRecovery"]:
    check(dead_recovery(case)==case["expected"],"dead recovery "+case["name"])
policy=SCHEMA["definitions"]["BootChannel"]["const"]
check(policy["maximumAttempts"]==5 and policy["backoffMilliseconds"]==60000 and policy["backoffMaximumMilliseconds"]==3600000,"channel policy")
for code,row in policy["messages"].items(): check(bool(row["en"]) and bool(row["de"]),"channel message "+code)
WATCH=SCHEMA["definitions"]["StartWatch"]["const"]
def start_verdict(case):
    if case["darwin"] and case["protected"]: return "consent-pending"
    return "start-hung" if case["hangs"]>=WATCH["hangLimit"] else "retry"
for case in FIXTURE["startWatch"]: check(start_verdict(case)==case["expected"],"start watch "+case["name"])
check(WATCH["consentRecheckSeconds"]<WATCH["hungRecheckSeconds"],"a granted consent is looked at sooner than a hung start")
SHIM=open(os.path.join(ENTRY,"🐚️.sh"),encoding="utf8").read()
for variable,key in (("SEMIO_BOOT_WATCHDOG_SECONDS","watchdogSeconds"),("SEMIO_BOOT_CONSENT_RECHECK_SECONDS","consentRecheckSeconds"),("SEMIO_BOOT_HUNG_RECHECK_SECONDS","hungRecheckSeconds"),("SEMIO_BOOT_HANG_LIMIT","hangLimit")):
    defaults=set(re.findall(r"\$\{"+variable+r":-(\d+)\}",SHIM))
    check(defaults=={str(WATCH[key])},"the shim default of %s is the start watch policy %s"%(variable,key))
boot=open(os.path.join(ENTRY,[n for n in os.listdir(ENTRY) if n.endswith(".mjs")][0]),encoding="utf8").read()
check("retired" not in boot.split("export async function bootChannelV1")[1].split("\nconst restartFile")[0],"the boot channel names retired.json")

trampoline=open(os.path.join(ENTRY,"..","📜️script.ts"),encoding="utf8").read()
check(static_ok(trampoline),"the trampoline breaks the static import rule")
check("--trampoline-self-test" in trampoline,"the trampoline has no self-test")

names=sorted(os.listdir(ENTRY))
sources=[n for n in names if os.path.splitext(n)[1] in (".mjs",".sh",".ps1")]
check(len(sources)==3,"the entry directory must hold exactly one .mjs, .sh and .ps1")
manifest={"boot"+os.path.splitext(n)[1]:{"sha256":hashlib.sha256(open(os.path.join(ENTRY,n),"rb").read()).hexdigest(),"bytes":os.path.getsize(os.path.join(ENTRY,n))} for n in sources}
reader=os.path.normpath(os.path.join(ENTRY,*policy["readerSource"].split("/")))
check(os.path.isfile(reader),"the statfs reader of the policy exists")
manifest[policy["readerFile"]]={"sha256":hashlib.sha256(open(reader,"rb").read()).hexdigest(),"bytes":os.path.getsize(reader)}
closure=os.path.normpath(os.path.join(ENTRY,*policy["closureSource"].split("/")))
check(os.path.isfile(closure),"the gate closure of the policy exists")
manifest[policy["closureFile"]]={"sha256":hashlib.sha256(open(closure,"rb").read()).hexdigest(),"bytes":os.path.getsize(closure)}
check(set(manifest)=={"boot.mjs","boot.sh","boot.ps1",policy["readerFile"],policy["closureFile"]},"installed names")
check(set(SCHEMA["definitions"]["EntryManifest"]["properties"]["files"]["required"])==set(manifest),"the manifest schema requires the installed files")
check(all(re.fullmatch("[0-9a-f]{64}",v["sha256"]) for v in manifest.values()),"manifest hashes")

try:
    import jsonschema
    resolver=jsonschema.RefResolver.from_schema(SCHEMA)
    jsonschema.Draft7Validator({"$ref":"#/definitions/Fixture"},resolver=resolver).validate(FIXTURE)
    jsonschema.Draft7Validator({"$ref":"#/definitions/EntryManifest"},resolver=resolver).validate({"version":1,"bootVersion":1,"files":manifest,"worktree":"/w","module":"m","store":None,"installedMs":1})
except ImportError:
    pass
except Exception as error:
    failures.append("schema: %s"%error)

if failures:
    for line in failures: print("FAIL "+line)
    sys.exit(1)
print("entry oracle: all vectors agree")
