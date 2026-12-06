#!/usr/bin/env python3
import json, shutil, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "k"
LAND = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"
OVERLAY = LAND + "🪟️overlay/🟦️.ts"
RUN = LAND + "🎭️stage-run/🟦️.ts"
RUN_TEST = LAND + "🎭️stage-run/🧪️tests/🟦️.ts"
SYNC = LAND + "🎭️stage-run/🔁️change-sync/🟦️.ts"
SYNC_SCHEMA = LAND + "🎭️stage-run/🔁️change-sync/🧬️schema/🔣️.json"
SYNC_TEST = LAND + "🎭️stage-run/🔁️change-sync/🧪️tests/🟦️.ts"
SYNC_FIXTURE = LAND + "🎭️stage-run/🔁️change-sync/🧪️tests/sync-retention.json"
SYNC_ORACLE = LAND + "🎭️stage-run/🔁️change-sync/🧪️tests/🐍️sync-retention.py"
LAND_SCHEMA = LAND + "🧬️schema/🔣️.json"
MARK_TEST = LAND + "🧪️tests/♻️overlay-update/🟦️.ts"
MARK_FIXTURE = LAND + "🧪️tests/♻️overlay-update/🔣️overlay-marker.json"
MARK_ORACLE = LAND + "🧪️tests/♻️overlay-update/🐍️overlay-marker.py"
JOURNAL_SCHEMA = "🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧬️schema/🔣️.json"
NEW = [SYNC_FIXTURE, SYNC_ORACLE, MARK_FIXTURE, MARK_ORACLE]
EXISTING = [OVERLAY, RUN, RUN_TEST, SYNC, SYNC_SCHEMA, SYNC_TEST, LAND_SCHEMA, MARK_TEST, JOURNAL_SCHEMA]
CHECKOUT = EXISTING + NEW


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:100])
    return text.replace(old, new)


def dump(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def append(text, block):
    return text.rstrip("\n") + "\n\n" + block.strip("\n") + "\n"


HELD = {"version": 1, "epoch": "0123456789abcdef", "seq": 7, "at": 1000, "roots": ["✏️s"], "staged": ["✏️s/a.rs"]}
SYNC_CASES = [
    {"name": "no manifest", "held": None, "mode": "journal", "staged": ["✏️s/b.rs"], "keep": None},
    {"name": "full walk", "held": HELD, "mode": "full", "staged": ["✏️s/b.rs"], "keep": None},
    {"name": "journal adds the staged paths once", "held": HELD, "mode": "journal", "staged": ["✏️s/b.rs", "✏️s/a.rs"], "keep": {**HELD, "staged": ["✏️s/a.rs", "✏️s/b.rs"]}},
    {"name": "journal without new paths", "held": HELD, "mode": "journal", "staged": [], "keep": HELD},
]
MARK_CASES = [
    {"events": ["ok"], "rows": [{"mode": "cold", "marker": True}]},
    {"events": ["ok", "die", "ok"], "rows": [{"mode": "cold", "marker": True}, {"mode": "warm", "marker": True}, {"mode": "warm", "marker": True}]},
    {"events": ["die", "ok", "ok"], "rows": [{"mode": "cold", "marker": False}, {"mode": "cold", "marker": True}, {"mode": "warm", "marker": True}]},
    {"events": ["ok", "die", "die", "ok"], "rows": [{"mode": "cold", "marker": True}, {"mode": "warm", "marker": True}, {"mode": "warm", "marker": True}, {"mode": "warm", "marker": True}]},
]

SYNC_ORACLE_TEXT = '''import json,sys

def keep(held,mode,staged):
    if held is None or mode!="journal":
        return None
    seen=[]
    for path in held["staged"]+staged:
        if path not in seen:
            seen.append(path)
    return {**held,"staged":seen}

with open(sys.argv[1],encoding="utf-8") as handle:
    cases=json.load(handle)["cases"]
print(json.dumps([{**case,"keep":keep(case["held"],case["mode"],case["staged"])} for case in cases]))
'''

MARK_ORACLE_TEXT = '''import json,sys

def rows(events):
    marker=False
    out=[]
    for event in events:
        mode="warm" if marker else "cold"
        marker=marker or event=="ok"
        out.append({"mode":mode,"marker":marker})
    return out

with open(sys.argv[1],encoding="utf-8") as handle:
    cases=json.load(handle)["cases"]
print(json.dumps([{"events":case["events"],"rows":rows(case["events"])} for case in cases]))
'''

OVERLAY_MARKER_DOC_OLD = "it is written when a build ends and removed when the next build starts, so a build that died halfway is never mistaken for a tree that can be brought up to date."
OVERLAY_MARKER_DOC_NEW = "it is written when a cold build ends and stays through every warm build, which only updates in place and is safe to repeat after it died; a cold build that died leaves none, so a half clone is never mistaken for a tree that can be brought up to date."
OVERLAY_WARM_OLD = """ if(warm){
  rmSync(marker,{force:true});
  for(const name of readdirSync(overlay))if(!kept.has(name)&&!limits.overlay.rustRoots.includes(name))rmSync(join(overlay,name),{recursive:true,force:true});
 }else{"""
OVERLAY_WARM_NEW = """ if(warm){
  for(const name of readdirSync(overlay))if(name!==landOverlayMarkerV1&&!kept.has(name)&&!limits.overlay.rustRoots.includes(name))rmSync(join(overlay,name),{recursive:true,force:true});
 }else{"""

KEEP_FUNCTION = '''/** 🧷️ The manifest an interrupted run leaves: while a journal sync runs the manifest keeps the cursor and the age of the last complete sync and gains the paths this run stages, so a run that dies is replayed from the journal instead of walking the tree; a full walk, or a run without a manifest, leaves none.
 * @see ./🧪️tests/🐍️sync-retention.py the Python oracle of the rule */
export function stageKeepSyncManifestV1(held:StageSyncManifestV1|undefined,plan:Pick<StageSyncPlanV1,"mode">,staged:readonly string[]):StageSyncManifestV1|undefined{
 return held!==undefined&&plan.mode==="journal"?Object.freeze({...held,staged:[...new Set([...held.staged,...staged])]}):undefined;
}

'''

SYNC_TEST_BLOCK = '''test("an interrupted run keeps the cursor and the age of a journal sync and adds the staged paths; a full walk keeps nothing (fixture and python oracle)",()=>{
 const rows=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️sync-retention.py"),join(import.meta.dir,"sync-retention.json")],{encoding:"utf8",maxBuffer:1<<26}).stdout);
 expect(rows).toEqual(retention.cases);
 expect(retention.cases.length).toBeGreaterThan(3);
 for(const row of retention.cases)expect(stageKeepSyncManifestV1((row.held??undefined) as never,{mode:row.mode as "journal"|"full"},row.staged)??null,row.name).toEqual(row.keep as never);
});'''

MARK_TEST_BLOCK = '''const markerOracle=join(import.meta.dir,"🐍️overlay-marker.py"),markerFixture=join(import.meta.dir,"🔣️overlay-marker.json");

test("a build that dies keeps a warm overlay warm and leaves a cold one cold, and the next build converges (fixture and python oracle)",scratch(async directory=>{
 const cases=(await Bun.file(markerFixture).json()).cases as readonly Readonly<{events:readonly string[];rows:readonly Readonly<{mode:string;marker:boolean}>[]}>[];
 expect(JSON.parse(spawnSync("python3",["-I",markerOracle,markerFixture],{encoding:"utf8",maxBuffer:1<<26}).stdout)).toEqual(cases);
 const live=join(directory,"live"),base=join(directory,"base"),limits=readLandPolicyV1(),policy={...limits,overlay:{...limits.overlay,retain:true,roots:["lib"],rustRoots:[],rootFiles:[],links:[],inputs:[],mirrors:{}}} as unknown as typeof limits;
 put(live,"lib/b/c.ts","c\\n",1000);
 for(const [index,row] of cases.entries()){
  const overlay=join(base,"lane"+index),seen:{mode:string;marker:boolean}[]=[];
  for(const [step,event] of row.events.entries()){
   const modes:string[]=[],text=`a${index}${step}\\n`;
   put(live,"lib/a.ts",text,2000+index*10+step);
   const ports={
    update:async(source:string,target:string,signal?:AbortSignal)=>{modes.push("warm");if(event==="die")throw new Error("died");await landUpdateTreeV1(source,target,signal);},
    clone:async(source:string,target:string,signal?:AbortSignal)=>{modes.push("cold");if(event==="die")throw new Error("died");await landCloneTreeV1(source,target,signal);},
   };
   await landBuildOverlayV1(live,overlay,{entries:[],bytes:new Map()} as never,ports,policy).then(()=>undefined,()=>undefined);
   seen.push({mode:modes[0]!,marker:existsSync(join(overlay,landOverlayMarkerV1))});
   if(event==="ok")expect(readFileSync(join(overlay,"lib/a.ts"),"utf8")).toBe(text);
  }
  expect(seen,row.events.join()).toEqual(row.rows as never);
 }
}));'''


def overlay_edits(text):
    text = sub(text, OVERLAY_MARKER_DOC_OLD, OVERLAY_MARKER_DOC_NEW)
    return sub(text, OVERLAY_WARM_OLD, OVERLAY_WARM_NEW)


def run_edits(text):
    text = sub(text, "import {STAGE_SYNC_POLICY_V1,stagePlanSyncV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,", "import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageKeepSyncManifestV1,stagePlanSyncV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncManifestV1,")
    return sub(text, "\n  writeStageSyncManifestV1(manifest,undefined);\n", "\n  writeStageSyncManifestV1(manifest,stageKeepSyncManifestV1(readStageSyncManifestV1(manifest),plan,staged));\n")


RUN_TEST_OLD = """ const interrupted={...run,build:async()=>{throw new Error("interrupted refresh");}};
 await expect(stageTestV1(request,interrupted)).rejects.toThrow("interrupted refresh");
 lines.length=0;
 await stageTestV1(request,run);
 expect(lines.some(line=>line.includes("full walk"))).toBe(true);
"""
RUN_TEST_NEW = """ put(live,"✏️s/c/Cargo.toml","[package]\\nname=3\\n");rows=[["m",0,"✏️s/c/Cargo.toml"]];
 const interrupted={...run,build:async()=>{throw new Error("interrupted refresh");}};
 await expect(stageTestV1(request,interrupted)).rejects.toThrow("interrupted refresh");
 put(live,"✏️s/c/silent.txt","s2\\n");rows=[["m",0,"✏️s/c/Cargo.toml"],["m",0,"✏️s/c/silent.txt"]];
 lines.length=0;
 await stageTestV1(request,run);
 expect(lines.some(line=>line.includes("full walk"))).toBe(false);
 expect(lines.some(line=>line.includes("change journal"))).toBe(true);
 expect(readFileSync(join(overlay,"✏️s/c/Cargo.toml"),"utf8")).toBe(readFileSync(join(live,"✏️s/c/Cargo.toml"),"utf8"));
 expect(readFileSync(join(overlay,"✏️s/c/silent.txt"),"utf8")).toBe("s2\\n");
 expect(existsSync(join(overlay,"✏️s/c/new.txt"))).toBe(false);
"""


def run_test_edits(text):
    return sub(text, RUN_TEST_OLD, RUN_TEST_NEW)


def sync_edits(text):
    return sub(text, "const kindOf=(stat:Stats|undefined)", KEEP_FUNCTION + "const kindOf=(stat:Stats|undefined)")


def sync_schema_edits(text):
    text = sub(text, "or the option --resync leads to a full walk, which is also the fallback on machines without a journal.", "or the option --resync leads to a full walk, which is also the fallback on machines without a journal. A run that is interrupted keeps the cursor and the age of its manifest and adds the paths it staged, so the next run replays the journal from the last complete sync instead of walking the tree; only a full walk removes the manifest until it completes.")
    return sub(text, "oder die Option --resync führen zu einem vollen Lauf, der auch der Rückfall auf Rechnern ohne Journal ist.", "oder die Option --resync führen zu einem vollen Lauf, der auch der Rückfall auf Rechnern ohne Journal ist. Ein unterbrochener Lauf behält Cursor und Alter seines Manifests und fügt die Pfade hinzu, die er vorbereitet hat; der nächste Lauf spielt daher das Journal ab dem letzten vollständigen Abgleich ab, statt den Baum zu durchlaufen; nur ein voller Lauf entfernt das Manifest bis zu seinem Ende.")


def sync_test_edits(text):
    text = sub(text, 'import manifests from "./sync-manifests.json" with {type:"json"};', 'import manifests from "./sync-manifests.json" with {type:"json"};\nimport retention from "./sync-retention.json" with {type:"json"};')
    text = sub(text, "import {stageChangeActionV1,stagePlanSyncV1,", "import {stageChangeActionV1,stageKeepSyncManifestV1,stagePlanSyncV1,")
    return append(text, SYNC_TEST_BLOCK)


def land_schema_edits(text):
    return sub(text, 'false restores the clone per run."', 'A build that dies keeps the marker of a warm overlay, because the in-place update is safe to repeat and a cold clone of the whole tree and its removal are the events the daemon never gives back; only a cold build that dies leaves the overlay cold. false restores the clone per run."')


def mark_test_edits(text):
    text = sub(text, 'import {landCloneTreeV1,landSpawnWaitV1,landUpdateTreeV1} from "../../🪟️overlay/🟦️.ts";', 'import {landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landSpawnWaitV1,landUpdateTreeV1} from "../../🪟️overlay/🟦️.ts";\nimport {readLandPolicyV1} from "../../🟦️.ts";')
    return append(text, MARK_TEST_BLOCK)


def journal_schema_edits(text):
    text = sub(text, '"fenceTimeoutMilliseconds": 1500,', '"fenceTimeoutMilliseconds": 15000,')
    return sub(text, "and waiting for its record, so every change", "and waiting for its record (a lagging event daemon is waited for up to `fenceTimeoutMilliseconds`, because a refusal costs a walk of the whole tree), so every change")


def build(read):
    return {
        OVERLAY: overlay_edits(read(OVERLAY)),
        RUN: run_edits(read(RUN)),
        RUN_TEST: run_test_edits(read(RUN_TEST)),
        SYNC: sync_edits(read(SYNC)),
        SYNC_SCHEMA: sync_schema_edits(read(SYNC_SCHEMA)),
        SYNC_TEST: sync_test_edits(read(SYNC_TEST)),
        LAND_SCHEMA: land_schema_edits(read(LAND_SCHEMA)),
        MARK_TEST: mark_test_edits(read(MARK_TEST)),
        JOURNAL_SCHEMA: journal_schema_edits(read(JOURNAL_SCHEMA)),
        SYNC_FIXTURE: dump({"cases": SYNC_CASES}),
        SYNC_ORACLE: SYNC_ORACLE_TEXT,
        MARK_FIXTURE: dump({"cases": MARK_CASES}),
        MARK_ORACLE: MARK_ORACLE_TEXT,
    }


def oracle(text, fixture):
    with tempfile.TemporaryDirectory() as directory:
        script, data = Path(directory) / "oracle.py", Path(directory) / "fixture.json"
        script.write_text(text, encoding="utf-8")
        data.write_text(fixture, encoding="utf-8")
        run = subprocess.run([sys.executable, "-I", str(script), str(data)], capture_output=True, text=True, encoding="utf-8", check=True)
    return json.loads(run.stdout)


def verify(out):
    for rel, text in out.items():
        if rel.endswith(".json"):
            json.loads(text)
        assert len(str(STAGE / "tree" / rel)) < 256, rel
    assert oracle(out[SYNC_ORACLE], out[SYNC_FIXTURE]) == json.loads(out[SYNC_FIXTURE])["cases"]
    assert oracle(out[MARK_ORACLE], out[MARK_FIXTURE]) == json.loads(out[MARK_FIXTURE])["cases"]
    assert "rmSync(marker" not in out[OVERLAY] and "landOverlayMarkerV1)" in out[OVERLAY]
    assert 'writeFileSync(marker,"1\\n")' in out[OVERLAY]
    assert "stageKeepSyncManifestV1(readStageSyncManifestV1(manifest),plan,staged)" in out[RUN]
    assert json.loads(out[JOURNAL_SCHEMA])["definitions"] is not None
    assert '"fenceTimeoutMilliseconds": 15000' in out[JOURNAL_SCHEMA]
    for rel in (OVERLAY, RUN, RUN_TEST, SYNC, SYNC_TEST, MARK_TEST):
        ts, was = out[rel], (ROOT / rel).read_text(encoding="utf-8") if (ROOT / rel).exists() else ""
        for left, right in ("{}", "()", "[]"):
            assert ts.count(left) - ts.count(right) == was.count(left) - was.count(right), (rel, left)


def main():
    if "--dry" in sys.argv:
        for rel in NEW:
            assert not (ROOT / rel).exists(), rel
        out = build(lambda rel: (ROOT / rel).read_text(encoding="utf-8"))
        verify(out)
        print(f"dry run ok: {len(out)} files")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *CHECKOUT], cwd=ROOT, check=True)
    out = build(lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8") if (STAGE / "tree" / rel).exists() else (ROOT / rel).read_text(encoding="utf-8"))
    verify(out)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
