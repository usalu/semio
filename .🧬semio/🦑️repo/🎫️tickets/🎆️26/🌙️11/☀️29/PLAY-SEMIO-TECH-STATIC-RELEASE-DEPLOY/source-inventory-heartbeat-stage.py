#!/usr/bin/env python3
import json, math, shutil, sqlite3, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "i"
BUILD = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
PROFILE = BUILD + "⏱️profile/🟨️.mjs"
PROFILE_TYPES = BUILD + "⏱️profile/🟨️.d.mts"
PROFILE_TEST = BUILD + "⏱️profile/🧪️tests/🟦️.ts"
DOOR = BUILD + "🚪️door/🟦️.ts"
DOOR_POLICY = BUILD + "🚪️door/🔣️.json"
DOOR_SCHEMA = BUILD + "🚪️door/🧬️schema/🔣️.json"
DOOR_TEST = BUILD + "🚪️door/🧪️tests/🟦️.ts"
BOOT_FIXTURE = BUILD + "🏡️resident/🧪️tests/🌱️boot-phase/🧫️fixtures/🔣️.json"
SCRIPT = BUILD + "🚪️door/📜️script.ts"
STATUS = BUILD + "🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs"
HEARTBEAT_FIXTURE = BUILD + "🚪️door/🧪️tests/🔔️heartbeat/🔣️.json"
HEARTBEAT_TEST = BUILD + "🚪️door/🧪️tests/🔔️heartbeat/🟦️.ts"
CHECKOUT = [PROFILE, PROFILE_TYPES, PROFILE_TEST, DOOR, DOOR_POLICY, DOOR_SCHEMA, DOOR_TEST, BOOT_FIXTURE, SCRIPT, STATUS]
EMOJIS = ("⌛️", "🫀️", "🔔️")

TEXTS = {
    "texts": {
        "en": "[repo] still working after {seconds} s; last phase started: {phase}",
        "de": "[repo] arbeitet seit {seconds} s; zuletzt begonnene Phase: {phase}",
    },
    "tookTexts": {"en": " [took {phaseSeconds} s]", "de": " [dauerte {phaseSeconds} s]"},
    "openTexts": {
        "en": "; open phase: {openPhase} for {openSeconds} s",
        "de": "; offene Phase: {openPhase} seit {openSeconds} s",
    },
}

CASES = [
    {"name": "no phase has started yet", "processMilliseconds": 12000, "live": {},
     "en": "[repo] still working after 12 s; last phase started: ?",
     "de": "[repo] arbeitet seit 12 s; zuletzt begonnene Phase: ?"},
    {"name": "a running phase names its own elapsed time beside the process age", "processMilliseconds": 2043000,
     "live": {"phase": "source.capture (walked 4 files, now a.ts)", "open": {"phase": "source.capture", "milliseconds": 94400}},
     "en": "[repo] still working after 2043 s; last phase started: source.capture (walked 4 files, now a.ts); open phase: source.capture for 94 s",
     "de": "[repo] arbeitet seit 2043 s; zuletzt begonnene Phase: source.capture (walked 4 files, now a.ts); offene Phase: source.capture seit 94 s"},
    {"name": "a finished phase inside an open one is done, says what it took and names the open one", "processMilliseconds": 2043000,
     "live": {"phase": "source.inventory.imports (done)", "tookMilliseconds": 12400, "open": {"phase": "door.script", "milliseconds": 2040000}},
     "en": "[repo] still working after 2043 s; last phase started: source.inventory.imports (done) [took 12 s]; open phase: door.script for 2040 s",
     "de": "[repo] arbeitet seit 2043 s; zuletzt begonnene Phase: source.inventory.imports (done) [dauerte 12 s]; offene Phase: door.script seit 2040 s"},
    {"name": "a finished phase with nothing open says only what it took", "processMilliseconds": 5000,
     "live": {"phase": "source.served (done)", "tookMilliseconds": 1500},
     "en": "[repo] still working after 5 s; last phase started: source.served (done) [took 2 s]",
     "de": "[repo] arbeitet seit 5 s; zuletzt begonnene Phase: source.served (done) [dauerte 2 s]"},
    {"name": "a phase name that looks like a placeholder stays literal", "processMilliseconds": 7000,
     "live": {"phase": "{seconds}"},
     "en": "[repo] still working after 7 s; last phase started: {seconds}",
     "de": "[repo] arbeitet seit 7 s; zuletzt begonnene Phase: {seconds}"},
]

BOOT_CASES = [
    (2, {"name": "a finished phase with the heartbeat timing and an open phase still reads as finished",
         "log": "[repo] still working after 2043 s; last phase started: source.inventory.imports (done) [took 12 s]; open phase: door.script for 2040 s\n[script] {\"owner\":\"repository:build\"}\n",
         "en": "Waiting for the repo graph service ({ms} ms); it finished source.inventory.imports and has reported no phase since.",
         "de": "Warte auf den Repo-Graphdienst ({ms} ms); er hat source.inventory.imports abgeschlossen und seither keine Phase gemeldet."}),
    (3, {"name": "a running phase with progress and its open phase reads as running with its files",
         "log": "[repo] still working after 99 s; last phase started: source.capture (walked 432 files, now a.ts); open phase: source.capture for 9 s\n",
         "en": "Waiting for the repo graph service ({ms} ms); it is in source.capture (432 files).",
         "de": "Warte auf den Repo-Graphdienst ({ms} ms); er befindet sich in source.capture (432 files)."}),
]

SQL = """select replace(replace(json_extract(?1,'$.texts.'||?2),'{seconds}',cast(cast(round(?3/1000.0) as integer) as text)),'{phase}',?4)
 || coalesce(replace(json_extract(?1,'$.tookTexts.'||?2),'{phaseSeconds}',cast(cast(round(?5/1000.0) as integer) as text)),'')
 || coalesce(replace(replace(json_extract(?1,'$.openTexts.'||?2),'{openPhase}',?6),'{openSeconds}',cast(cast(round(?7/1000.0) as integer) as text)),'')"""


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:120])
    return text.replace(old, new)


def dump(value):
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def profile_edits(text):
    text = sub(text,
        "let lastPhase,lastProgress,lastWasPhase=false,openPhases=0;\n"
        "export function profilePhaseV1(phase,body,detail){\n"
        " lastPhase=phase;lastProgress=undefined;lastWasPhase=true;openPhases++;\n"
        " const close=()=>{openPhases--;if(lastPhase===phase)lastProgress=undefined;};\n",
        "let lastPhase,lastProgress,lastWasPhase=false,lastEntry;const openPhases=[];\n"
        "export function profilePhaseV1(phase,body,detail){\n"
        " const entry={phase,start:performance.now(),end:NaN};\n"
        " lastPhase=phase;lastProgress=undefined;lastWasPhase=true;lastEntry=entry;openPhases.push(entry);\n"
        " const close=()=>{entry.end=performance.now();const at=openPhases.indexOf(entry);if(at>=0)openPhases.splice(at,1);if(lastPhase===phase)lastProgress=undefined;};\n")
    text = sub(text,
        "export function profileMarkV1(phase,detail){lastPhase=phase;lastProgress=undefined;lastWasPhase=false;repoProfileV1().mark(phase,detail);}",
        "export function profileMarkV1(phase,detail){const at=performance.now();lastPhase=phase;lastProgress=undefined;lastWasPhase=false;lastEntry={phase,start:at,end:at};repoProfileV1().mark(phase,detail);}")
    text = sub(text,
        "or by `(done)` once every phase has ended and none started since (a marker never ends), also while the profile is off;",
        "or by `(done)` once that phase has ended and none started since (a marker never ends, an enclosing phase may still be open), also while the profile is off;")
    text = sub(text,
        'openPhases===0&&lastWasPhase?lastPhase+" (done)":lastPhase;}',
        'lastWasPhase&&!Number.isNaN(lastEntry.end)?lastPhase+" (done)":lastPhase;}\n'
        "/** ⌛️ What the process is doing right now, as the front door's heartbeat reports it: the phase started last as {@link profileCurrentPhaseV1} names it, what that phase took once it has ended, and the innermost phase still open with the milliseconds it has been open, so an enclosing phase is named even when the last started one is finished. */\n"
        "export function profileLiveV1(now=performance.now()){\n"
        " const open=openPhases.at(-1),ended=lastWasPhase&&lastEntry!==undefined&&!Number.isNaN(lastEntry.end);\n"
        " return Object.freeze({phase:profileCurrentPhaseV1(),...ended?{tookMilliseconds:lastEntry.end-lastEntry.start}:{},...open===undefined?{}:{open:Object.freeze({phase:open.phase,milliseconds:now-open.start})}});\n"
        "}")
    return text


def profile_types_edits(text):
    return sub(text,
        "export function profileCurrentPhaseV1():string|undefined;",
        "export function profileCurrentPhaseV1():string|undefined;\n"
        "/** ⌛️ The open phase and the milliseconds it has been open. */\n"
        "export interface RepoProfileOpenV1{readonly phase:string;readonly milliseconds:number}\n"
        "/** ⌛️ The phase started last as named by `profileCurrentPhaseV1`, what it took once ended, and the innermost phase still open. */\n"
        "export interface RepoProfileLiveV1{readonly phase:string|undefined;readonly tookMilliseconds?:number;readonly open?:RepoProfileOpenV1}\n"
        "export function profileLiveV1(now?:number):RepoProfileLiveV1;")


NEW_PROFILE_TEST = '''
test("the live view names the open phase with its own elapsed time and what the last phase took",async()=>{
 const {profileLiveV1,profilePhaseV1}=await import("../🟨️.mjs");
 await profilePhaseV1("lane.live-outer",async()=>{
  await profilePhaseV1("lane.live-inner",async()=>{await Bun.sleep(20);});
  const finished=profileLiveV1();
  expect(finished.phase).toBe("lane.live-inner (done)");
  expect(finished.open?.phase).toBe("lane.live-outer");
  expect(finished.tookMilliseconds).toBeGreaterThanOrEqual(15);
  expect(finished.open!.milliseconds).toBeGreaterThanOrEqual(finished.tookMilliseconds!);
  await profilePhaseV1("lane.live-running",async()=>{
   const running=profileLiveV1(performance.now()+5000);
   expect(running.phase).toBe("lane.live-running");
   expect(running.tookMilliseconds).toBeUndefined();
   expect(running.open).toEqual({phase:"lane.live-running",milliseconds:expect.any(Number)});
   expect(running.open!.milliseconds).toBeGreaterThanOrEqual(5000);
  });
 });
 expect(profileLiveV1().open).toBeUndefined();
});
'''


def profile_test_edits(text):
    text = sub(text,
        'expect(profileCurrentPhaseV1()).toBe("lane.done-inner");});',
        'expect(profileCurrentPhaseV1()).toBe("lane.done-inner (done)");});')
    return sub(text,
        'expect(profileCurrentPhaseV1()).toBe("lane.done-failing (done)");\n});\n',
        'expect(profileCurrentPhaseV1()).toBe("lane.done-failing (done)");\n});\n' + NEW_PROFILE_TEST)


RENDER = '''/** 🫀️ The live state of the process as the profile reports it: the phase started last (with `(done)` or its progress), what that phase took once ended, and the innermost phase still open. */
export type BuildDoorLiveV1=Readonly<{phase?:string;tookMilliseconds?:number;open?:Readonly<{phase:string;milliseconds:number}>}>;

/** 🫀️ Words one heartbeat line in one language from the policy texts: the process age, the phase started last, what it took when it has ended and the open phase with its own elapsed time; every placeholder is filled in one pass, so a phase name that looks like a placeholder stays literal.
 * @see ./🧬️schema/🔣️.json */
export function renderBuildDoorLivenessV1(rules:BuildDoorPolicyV1["liveness"],language:"en"|"de",processMilliseconds:number,live:BuildDoorLiveV1):string{
 const seconds=(milliseconds:number)=>String(Math.round(milliseconds/1000)),fill=(text:string,values:Readonly<Record<string,string>>)=>text.replace(/\\{(\\w+)\\}/gu,(hole,name:string)=>values[name]??hole);
 return fill(rules.texts[language],{seconds:seconds(processMilliseconds),phase:live.phase??rules.unknownPhase})
  +(live.tookMilliseconds===undefined?"":fill(rules.tookTexts[language],{phaseSeconds:seconds(live.tookMilliseconds)}))
  +(live.open===undefined?"":fill(rules.openTexts[language],{openPhase:live.open.phase,openSeconds:seconds(live.open.milliseconds)}));
}

'''


def door_edits(text):
    assert text.count("profileCurrentPhaseV1") == 2, text.count("profileCurrentPhaseV1")
    text = sub(text, "import {profileCurrentPhaseV1,profilePhaseV1} from", "import {profileLiveV1,profilePhaseV1} from")
    text = sub(text,
        'unknownPhase:string;texts:Readonly<Record<"en"|"de",string>>}>',
        'unknownPhase:string;texts:Readonly<Record<"en"|"de",string>>;tookTexts:Readonly<Record<"en"|"de",string>>;openTexts:Readonly<Record<"en"|"de",string>>}>')
    text = sub(text, "/** 💓️ Says every few seconds what the front door works on", RENDER + "/** 💓️ Says every few seconds what the front door works on")
    text = sub(text,
        "the phase is the one the profile started last. Returns the call that stops it.",
        "it names the phase the profile started last (`(done)` once it ended, with what it took) and the innermost phase still open with its own elapsed time, beside the age of the process. Returns the call that stops it.")
    text = sub(text, "phase?:()=>string|undefined;delaysMilliseconds", "live?:()=>BuildDoorLiveV1;delaysMilliseconds")
    text = sub(text, "phase=options.phase??profileCurrentPhaseV1,now=", "live=options.live??profileLiveV1,now=")
    return sub(text,
        'const beat=()=>{if(stopped)return;const seconds=String(Math.round((now()-started)/1000)),current=phase()??rules.unknownPhase;for(const language of languages)write(rules.texts[language].replace("{seconds}",()=>seconds).replace("{phase}",()=>current));schedule();};',
        "const beat=()=>{if(stopped)return;const elapsed=now()-started,state=live();for(const language of languages)write(renderBuildDoorLivenessV1(rules,language,elapsed,state));schedule();};")


def policy_edits(text):
    return sub(text,
        '''    "texts": {
      "en": "[repo] still working after {seconds} s; last phase started: {phase}",
      "de": "[repo] arbeitet seit {seconds} s; zuletzt begonnene Phase: {phase}"
    }
  },''',
        '''    "texts": {
      "en": "[repo] still working after {seconds} s; last phase started: {phase}",
      "de": "[repo] arbeitet seit {seconds} s; zuletzt begonnene Phase: {phase}"
    },
    "tookTexts": {
      "en": " [took {phaseSeconds} s]",
      "de": " [dauerte {phaseSeconds} s]"
    },
    "openTexts": {
      "en": "; open phase: {openPhase} for {openSeconds} s",
      "de": "; offene Phase: {openPhase} seit {openSeconds} s"
    }
  },''')


def schema_edits(text):
    text = sub(text,
        '"required": ["delaysSeconds", "repeatSeconds", "unknownPhase", "texts"],',
        '"required": ["delaysSeconds", "repeatSeconds", "unknownPhase", "texts", "tookTexts", "openTexts"],')
    return sub(text,
        '"unknownPhase": { "type": "string", "minLength": 1 },\n        "texts": { "$ref": "#/definitions/LocalizedText" }',
        '"unknownPhase": { "type": "string", "minLength": 1 },\n        "texts": { "$ref": "#/definitions/LocalizedText" },\n        "tookTexts": { "$ref": "#/definitions/LocalizedText" },\n        "openTexts": { "$ref": "#/definitions/LocalizedText" }')


def door_test_edits(text):
    text = sub(text, 'phase: () => "source.capture", delaysMilliseconds: [5, 10, 20]', 'live: () => ({ phase: "source.capture" }), delaysMilliseconds: [5, 10, 20]')
    return sub(text, "phase: () => undefined, delaysMilliseconds: [1]", "live: () => ({}), delaysMilliseconds: [1]")


STATUS_OLD = "/** 📊 Observe a live generation without capturing the current source graph. */\n"
STATUS_NEW = (
    "/** 📊 Observe a live generation without capturing the current source graph; the caller owns the cancellation, so the signal is required.\n"
    " * @param {{root:string;args:readonly string[];languages:readonly string[];environment?:NodeJS.ProcessEnv;platform?:NodeJS.Platform;stdout?:{write(text:string):unknown};stderr?:{write(text:string):unknown};signal:AbortSignal}} options\n"
    " * @returns {Promise<number>} */\n"
)


def status_edits(text):
    return sub(text, STATUS_OLD, STATUS_NEW)


SCRIPT_OLD = (
    'const{findBuildDoorRootV1}=await import("./🟦️.ts"),{runReadOnlyHostStatusV1}=await import("../🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs");'
    'process.exitCode=await runReadOnlyHostStatusV1({root:findBuildDoorRootV1(import.meta.dirname),args:status.args,languages:[status.language,...["en","de"].filter(language=>language!==status.language)]});}'
)
SCRIPT_NEW = (
    'const{findBuildDoorRootV1}=await import("./🟦️.ts"),{runReadOnlyHostStatusV1}=await import("../🏡️resident/⌨️command/🌐️host/🔭️status/🟨️.mjs"),controller=new AbortController(),'
    'interrupt=()=>{controller.abort();process.exitCode=130;},terminate=()=>{controller.abort();process.exitCode=143;};\n'
    '  process.once("SIGINT",interrupt);process.once("SIGTERM",terminate);\n'
    '  try{const code=await runReadOnlyHostStatusV1({root:findBuildDoorRootV1(import.meta.dirname),args:status.args,languages:[status.language,...["en","de"].filter(language=>language!==status.language)],signal:controller.signal});if(!controller.signal.aborted)process.exitCode=code;}'
    'finally{process.off("SIGINT",interrupt);process.off("SIGTERM",terminate);}\n }'
)


def script_edits(text):
    return sub(text, SCRIPT_OLD, SCRIPT_NEW)


def boot_fixture_edits(text):
    assert dump(json.loads(text)) == text
    value = json.loads(text)
    for index, row in BOOT_CASES:
        value["cases"].insert(index, row)
    return dump(value)


HEARTBEAT_TEST_TEXT = '''/** 🔔️ Contract: the `[repo] still working` heartbeat names the phase started last (`(done)` once it ended, with what it took), the innermost phase still open with its own elapsed time, and the age of the process, in both languages, word for word as the language-agnostic fixture says and as SQLite renders the same texts.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import policy from "../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import {renderBuildDoorLivenessV1,type BuildDoorLiveV1,type BuildDoorPolicyV1} from "../../🟦️.ts";

const rules=(policy as BuildDoorPolicyV1).liveness,languages=["en","de"] as const;
const holes=(text:string)=>[...text.matchAll(/\\{(\\w+)\\}/gu)].map(match=>match[1]).sort().join(",");

test("the heartbeat words the process age, the last phase and the open phase as the fixture says, checked against SQLite",()=>{
 const database=new Database(":memory:");
 try{
  const query=database.query(`__SQL__`);
  for(const row of fixture.cases)for(const language of languages){
   const live=row.live as BuildDoorLiveV1,line=renderBuildDoorLivenessV1(rules,language,row.processMilliseconds,live);
   expect(line,row.name+" "+language).toBe(row[language]);
   const oracle=query.get(JSON.stringify(rules),language,row.processMilliseconds,live.phase??rules.unknownPhase,live.tookMilliseconds??null,live.open?.phase??null,live.open?.milliseconds??null) as {text:string};
   expect(line,row.name+" "+language+" oracle").toBe(oracle.text);
  }
 }finally{database.close();}
});

test("the heartbeat texts keep the same placeholders in both languages",()=>{
 for(const language of languages){
  expect(holes(rules.texts[language]),language).toBe("phase,seconds");
  expect(holes(rules.tookTexts[language]),language).toBe("phaseSeconds");
  expect(holes(rules.openTexts[language]),language).toBe("openPhase,openSeconds");
 }
});
'''.replace("__SQL__", SQL.replace("\n", "\n  "))


def new_files():
    return {
        HEARTBEAT_FIXTURE: dump({"cases": CASES}),
        HEARTBEAT_TEST: HEARTBEAT_TEST_TEXT,
    }


EDITS = {
    PROFILE: profile_edits,
    PROFILE_TYPES: profile_types_edits,
    PROFILE_TEST: profile_test_edits,
    DOOR: door_edits,
    DOOR_POLICY: policy_edits,
    DOOR_SCHEMA: schema_edits,
    DOOR_TEST: door_test_edits,
    BOOT_FIXTURE: boot_fixture_edits,
    SCRIPT: script_edits,
    STATUS: status_edits,
}


def build(read):
    out = {rel: edit(read(rel)) for rel, edit in EDITS.items()}
    out.update(new_files())
    return out


def balance(text):
    return tuple(text.count(char) for char in "{}()[]")


def mirror(rules, language, process_ms, live):
    def seconds(ms):
        return str(math.floor(ms / 1000 + 0.5))

    def fill(text, values):
        out, index = "", 0
        while index < len(text):
            if text[index] == "{" and "}" in text[index:]:
                end = text.index("}", index)
                name = text[index + 1:end]
                if name.isidentifier() and name in values:
                    out += values[name]
                    index = end + 1
                    continue
            out += text[index]
            index += 1
        return out
    line = fill(rules["texts"][language], {"seconds": seconds(process_ms), "phase": live.get("phase", rules["unknownPhase"])})
    if "tookMilliseconds" in live:
        line += fill(rules["tookTexts"][language], {"phaseSeconds": seconds(live["tookMilliseconds"])})
    if "open" in live:
        line += fill(rules["openTexts"][language], {"openPhase": live["open"]["phase"], "openSeconds": seconds(live["open"]["milliseconds"])})
    return line


def verify(out, read):
    for rel, text in out.items():
        if rel.endswith(".json"):
            json.loads(text)
        assert len(str(STAGE / "tree" / rel)) < 256, rel
        if rel in EDITS and not rel.endswith(".json"):
            old = read(rel)
            delta = [new - before for new, before in zip(balance(text), balance(old))]
            assert delta[0] == delta[1] and delta[2] == delta[3] and delta[4] == delta[5], (rel, delta)
    rules = json.loads(out[DOOR_POLICY])["liveness"]
    schema = json.loads(out[DOOR_SCHEMA])["properties"]["liveness"]
    assert set(schema["required"]) == set(schema["properties"]) == {"delaysSeconds", "repeatSeconds", "unknownPhase", "texts", "tookTexts", "openTexts"}
    assert set(rules) == set(schema["properties"])
    for key in ("texts", "tookTexts", "openTexts"):
        assert set(rules[key]) == {"en", "de"}
    holes = lambda text: sorted(set(part.split("}")[0] for part in text.split("{")[1:]))
    for language in ("en", "de"):
        assert holes(rules["texts"][language]) == ["phase", "seconds"]
        assert holes(rules["tookTexts"][language]) == ["phaseSeconds"]
        assert holes(rules["openTexts"][language]) == ["openPhase", "openSeconds"]
    database = sqlite3.connect(":memory:")
    for row in json.loads(out[HEARTBEAT_FIXTURE])["cases"]:
        live = row["live"]
        for language in ("en", "de"):
            args = (json.dumps(rules), language, row["processMilliseconds"], live.get("phase", rules["unknownPhase"]), live.get("tookMilliseconds"), live.get("open", {}).get("phase"), live.get("open", {}).get("milliseconds"))
            oracle = database.execute(SQL, args).fetchone()[0]
            assert oracle == row[language] == mirror(rules, language, row["processMilliseconds"], live), (row["name"], language, oracle, row[language])
    boot = json.loads(out[BOOT_FIXTURE])["cases"]
    assert len(boot) == 5 and boot[2]["log"].count("(done) [took") == 1
    regex = __import__("re").compile(r"^\[repo\] still working after \d+ s; last phase started: (\S+)(?: \((done)\))?(?: \(walked (\d+) files)?", __import__("re").M)
    done, running = (regex.search(row["log"]) for row in boot[2:4])
    assert done.groups() == ("source.inventory.imports", "done", None) and running.groups() == ("source.capture", None, "432")
    for rel, text in out.items():
        if rel in EDITS:
            for emoji in EMOJIS:
                assert emoji not in read(rel), (rel, emoji)
    assert "openPhases++" not in out[PROFILE] and "openPhases--" not in out[PROFILE] and "openPhases===0" not in out[PROFILE]
    assert "signal:controller.signal" in out[SCRIPT] and 'process.once("SIGINT",interrupt)' in out[SCRIPT] and "@param {{root:string" in out[STATUS] and "signal:AbortSignal}} options" in out[STATUS]
    assert "phase()??" not in out[DOOR] and "profileCurrentPhaseV1" not in out[DOOR]


def main():
    if "--dry" in sys.argv:
        read = lambda rel: (ROOT / rel).read_text(encoding="utf-8")
        out = build(read)
        verify(out, read)
        print(f"dry run ok: {len(out)} files")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *CHECKOUT], cwd=ROOT, check=True)
    read = lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8")
    out = build(read)
    verify(out, read)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
