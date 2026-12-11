# executed inside apply-sv.py: uses M, SUP, plan, piece, json, os, sys
def current(path): return plan[path] if path in plan else open(path, encoding="utf8").read()
def put(path, text): plan[path] = text
def once(path, old, new, marker):
    text = current(path)
    if marker in text: return
    if text.count(old) != 1: sys.exit(f"anchor not unique/found ({text.count(old)}): {path}: {old[:70]!r}")
    put(path, text.replace(old, new))
def suffix(path, add, marker):
    text = current(path)
    if marker not in text: put(path, text.rstrip("\n") + "\n" + add)

# ts: current plan content for the supervisor file
ts = os.path.join(SUP, "🟦️.ts")
if ts not in plan: plan[ts] = open(ts, encoding="utf8").read()
# (the generic loop above already applied its edits into plan[ts] when changed; if all were present plan[ts] equals disk)

# schema
sp = os.path.join(SUP, "🧬️schema", "🔣️.json")
schema = json.loads(current(sp))
defs = schema["definitions"]
if "SupervisorDirective" not in defs:
    defs["Policy"]["const"]["directivePollMs"] = 5000
    defs["Messages"] = {"description": "EN: the bilingual words of the outcome of a directed restart; `{sequence}` and `{by}` are filled in. DE: Die zweisprachigen Worte des Ergebnisses eines angewiesenen Neustarts.", "const": {
        "stopping": {"en": "The boot stage stopped the daemon on the directed restart {sequence} of {by} and exits for its respawn (not a watchdog kill)", "de": "Die Boot-Stufe hat den Daemon auf den angewiesenen Neustart {sequence} von {by} beendet und beendet sich für den Neustart (kein Wächter-Abschuss)"},
        "restarted": {"en": "The boot stage restarted after the directed restart {sequence} of {by}", "de": "Die Boot-Stufe wurde nach dem angewiesenen Neustart {sequence} von {by} neu gestartet"}}}
    defs["SupervisorDirective"] = {"description": "EN: one order to the boot stage of one origin to stop its daemon gracefully (SIGTERM, `drainMs` before the kill, default `graceMs`) and respawn it from the code of the worktree. The file `supervisor-restart.json` of the origin folder in the store holds at most one. The stage reads only this file, with its own plain file read (never through the store guard, the attester or the daemon), polls it every `directivePollMs`, runs a `sequence` once (it records the sequence in `.cache/f/boot/directed-handled.json` before it stops the daemon), ignores every sequence it handled and refuses a file of another origin or of another shape with an outcome. The stage ends with exit code 75, which is no watchdog kill: no `loop-blocked-restart.json` is written and no code digest is refused. DE: Ein Auftrag an die Boot-Stufe eines Ursprungs, ihren Daemon geordnet zu beenden (SIGTERM, `drainMs` vor dem Abschuss, Standard `graceMs`) und aus dem Code des Arbeitsverzeichnisses neu zu starten. Die Datei `supervisor-restart.json` im Ursprungsverzeichnis des Stores enthält höchstens einen. Die Stufe liest nur diese Datei, mit eigenem einfachem Dateilesen (nie über den Store-Wächter, den Bezeuger oder den Daemon), fragt sie alle `directivePollMs` ab, führt eine `sequence` einmal aus (sie hält sie in `.cache/f/boot/directed-handled.json` fest, bevor sie den Daemon beendet), ignoriert jede behandelte Sequenz und weist eine Datei eines anderen Ursprungs oder anderer Form mit einem Ergebnis zurück. Die Stufe endet mit Exit-Code 75; das ist kein Wächter-Abschuss: es wird kein `loop-blocked-restart.json` geschrieben und kein Code-Digest abgelehnt.",
        "type": "object", "additionalProperties": False, "required": ["version", "originId", "by", "sequence", "wallMs", "reason"],
        "properties": {"version": {"const": 1}, "originId": {"type": "string", "pattern": "^[a-z0-9][a-z0-9-]{0,39}$"}, "by": {"type": "string", "pattern": "^[A-Za-z0-9._-]{1,64}$"}, "sequence": {"type": "integer", "minimum": 1, "maximum": 9007199254740991}, "wallMs": {"$ref": "#/definitions/Count"}, "reason": {"type": "string", "maxLength": 500}, "drainMs": {"type": "integer", "minimum": 1000, "maximum": 300000}}}
    defs["DirectedOutcome"] = {"description": "EN: the outcome of one order, local in `.cache/f/boot/directed-restart.json` and published as `supervisor-outcome.json` in the origin folder: `stopping` (the daemon ended, `exitCode` is its own, `forced` when it was killed after the drain), `restarted` (the new stage process is up) or `refused` (the file was not an order for this origin, `reason` is `shape` or `origin`). `classification` is `directed-restart`, never a watchdog kill. DE: Das Ergebnis eines Auftrags, lokal in `.cache/f/boot/directed-restart.json` und als `supervisor-outcome.json` im Ursprungsverzeichnis veröffentlicht.",
        "type": "object", "additionalProperties": False, "required": ["version", "originId", "sequence", "by", "state", "classification", "pid", "atMs", "exitCode", "forced", "reason", "message"],
        "properties": {"version": {"const": 1}, "originId": {"type": "string"}, "sequence": {"$ref": "#/definitions/Count"}, "by": {"type": "string"}, "state": {"enum": ["stopping", "restarted", "refused"]}, "classification": {"enum": ["directed-restart", "refused-directive"]}, "pid": {"$ref": "#/definitions/Count"}, "atMs": {"$ref": "#/definitions/Count"}, "exitCode": {"type": ["integer", "null"]}, "forced": {"type": "boolean"}, "reason": {"type": "string", "maxLength": 500}, "message": {"type": "object", "additionalProperties": False, "required": ["en", "de"], "properties": {"en": {"type": "string"}, "de": {"type": "string"}}}}}
    defs["DirectiveCase"] = {"type": "object", "additionalProperties": False, "required": ["name", "present", "originId", "handled", "expected"], "properties": {"name": {"type": "string"}, "present": {"type": "boolean"}, "content": {}, "originId": {"type": "string"}, "handled": {"$ref": "#/definitions/Count"}, "expected": {"enum": ["idle", "due", "refused-shape", "refused-origin"]}}}
    defs["Fixture"]["required"].append("directive")
    defs["Fixture"]["properties"]["directive"] = {"type": "array", "items": {"$ref": "#/definitions/DirectiveCase"}}
    put(sp, json.dumps(schema, indent=2, ensure_ascii=False) + "\n")

# fixture rows
fp = os.path.join(SUP, "🧪️tests", "🧫️fixtures", "🔣️.json")
good = {"version": 1, "originId": "g1-m18", "by": "g1-server", "sequence": 3, "wallMs": 1, "reason": "store guard latched"}
rows = [("no file", False, None, 0, "idle"), ("a due order", True, good, 2, "due"), ("with a drain bound", True, {**good, "drainMs": 5000}, 0, "due"),
 ("the handled sequence", True, good, 3, "idle"), ("an older sequence", True, good, 4, "idle"), ("another origin", True, {**good, "originId": "g1-m02"}, 0, "refused-origin"),
 ("not an object", True, [1], 0, "refused-shape"), ("null", True, None, 0, "refused-shape"), ("an unknown key", True, {**good, "extra": 1}, 0, "refused-shape"),
 ("a wrong version", True, {**good, "version": 2}, 0, "refused-shape"), ("sequence zero", True, {**good, "sequence": 0}, 0, "refused-shape"), ("a fractional sequence", True, {**good, "sequence": 1.5}, 0, "refused-shape"),
 ("a by with a space", True, {**good, "by": "g1 server"}, 0, "refused-shape"), ("a reason of 501 characters", True, {**good, "reason": "x" * 501}, 0, "refused-shape"),
 ("a drain below one second", True, {**good, "drainMs": 999}, 0, "refused-shape"), ("a missing reason", True, {k: v for k, v in good.items() if k != "reason"}, 0, "refused-shape")]
def row(name, present, content, handled, expected):
    value = {"name": name, "present": present, **({"content": content} if present else {}), "originId": "g1-m18", "handled": handled, "expected": expected}
    return "  " + json.dumps(value, ensure_ascii=False, separators=(", ", ": "))
ftext = current(fp)
if '"directive"' not in ftext:
    body = ftext.rstrip("\n")
    assert body.endswith("\n}")
    put(fp, body[:-2] + ',\n "directive": [\n' + ",\n".join(row(*r) for r in rows) + "\n ]\n}\n")

# rust twin
rp = os.path.join(SUP, "🦀️.rs")
rust = '''/// 🛰️ The verdict on the content of an order file of the boot stage (`SupervisorDirective` of the schema), byte-compatible with `directiveVerdictV1` of the TypeScript supervisor: no file or a handled sequence is `Idle`, a closed order of this origin with a newer sequence is `Due`, anything else is refused as `RefusedShape` or `RefusedOrigin`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Directive { Idle, Due, RefusedShape, RefusedOrigin }

/// 🛰️ Judges one order file (`None` when the file is absent).
pub fn directive_verdict(content: Option<&Value>, origin: &str, handled: u64) -> Directive {
    let Some(value) = content else { return Directive::Idle };
    let Some(map) = value.as_object() else { return Directive::RefusedShape };
    let whole = |key: &str, low: u64, high: u64| map.get(key).and_then(Value::as_u64).is_some_and(|number| (low..=high).contains(&number));
    let by = map.get("by").and_then(Value::as_str).is_some_and(|text| (1..=64).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-')));
    let closed = map.keys().all(|key| ["version", "originId", "by", "sequence", "wallMs", "reason", "drainMs"].contains(&key.as_str()))
        && map.get("version").and_then(Value::as_u64) == Some(1) && map.get("originId").is_some_and(Value::is_string) && by
        && whole("sequence", 1, 9_007_199_254_740_991) && whole("wallMs", 0, 9_007_199_254_740_991)
        && map.get("reason").and_then(Value::as_str).is_some_and(|text| text.encode_utf16().count() <= 500)
        && (!map.contains_key("drainMs") || whole("drainMs", 1000, 300_000));
    if !closed { Directive::RefusedShape }
    else if map["originId"].as_str() != Some(origin) { Directive::RefusedOrigin }
    else if map["sequence"].as_u64().is_some_and(|sequence| sequence <= handled) { Directive::Idle }
    else { Directive::Due }
}

'''
once(rp, "/// 🚪️ What the service shim does after the daemon ended", rust + "/// 🚪️ What the service shim does after the daemon ended", "pub enum Directive")
rt = os.path.join(SUP, "🧪️tests", "🦀️.rs")
rtest = '''
#[test]
fn an_order_file_gets_the_verdict_of_the_fixture() {
    let (fixture, mut root) = (fixture(), ROOT.clone());
    root["$ref"] = json!("#/definitions/DirectiveCase");
    let check = OwnedJsonSchemaValidator::compile(&root.to_string()).unwrap();
    for case in fixture["directive"].as_array().unwrap() {
        check.validate_json(&case.to_string()).unwrap();
        let content = case["present"].as_bool().unwrap().then(|| &case["content"]);
        let got = match directive_verdict(content, case["originId"].as_str().unwrap(), case["handled"].as_u64().unwrap()) { Directive::Idle => "idle", Directive::Due => "due", Directive::RefusedShape => "refused-shape", Directive::RefusedOrigin => "refused-origin" };
        assert_eq!(got, case["expected"].as_str().unwrap(), "{case}");
    }
}
'''
suffix(rt, rtest, "an_order_file_gets_the_verdict_of_the_fixture")

# ts tests
tt = os.path.join(SUP, "🧪️tests", "🟦️.ts")
once(tt, 'import {bootLimitsV1,stallDueV1,stampLogLineV1} from "../🟦️.ts";', 'import {bootLimitsV1,directiveVerdictV1,stallDueV1,stampLogLineV1} from "../🟦️.ts";', "directiveVerdictV1")
suffix(tt, '''
test("an order file gets the verdict of the fixture",()=>{
 const rows=(fixture as unknown as {directive:{name:string;present:boolean;content?:unknown;originId:string;handled:number;expected:string}[]}).directive;
 expect(rows.length).toBeGreaterThan(10);
 for(const row of rows){
  const got=directiveVerdictV1(row.present?row.content:undefined,row.originId,row.handled),label=got.kind==="refused"?`refused-${got.why}`:got.kind;
  expect(label,row.name).toBe(row.expected);
 }
});
''', "an order file gets the verdict of the fixture")
newtest = os.path.join(SUP, "🧪️tests", "🛰️directed.ts")
if not os.path.exists(newtest): put(newtest, piece("directed-test.ts"))

# store guard: a latch by leaked calls has a start too
rs = os.path.join(M, "🛡️resilience", "🟦️.ts")
once(rs, "call<T>(work:()=>Promise<T>):Promise<T>;outstanding():number};", "call<T>(work:()=>Promise<T>):Promise<T>;outstanding():number;latchedSince():number|undefined};", "latchedSince():number|undefined")
once(rs, "  outstanding:()=>(turning?1:0)+(calling?1:0)+(probing===undefined?0:1),\n", "  outstanding:()=>(turning?1:0)+(calling?1:0)+(probing===undefined?0:1),\n  latchedSince:()=>{if(state!==\"ok\")return since;return leakedCount()<leakedCallsMaximumV1?undefined:[...leaks.values()].sort((left,right)=>left-right)[leakedCallsMaximumV1-1];},\n", "latchedSince:()=>")
rtt = os.path.join(M, "🛡️resilience", "🧪️tests", "🟦️.ts")
suffix(rtt, '''
test("a guard latched by leaked calls while its state reads ok reports when the latch began, so the daemon can end itself",async()=>{
 const guard=createStoreGuardV1({deadlineMs:40,now:Date.now,changed:()=>{},probe:async()=>true});
 expect(guard.latchedSince()).toBeUndefined();
 const began:number[]=[];
 for(let leak=0;leak<4;leak++){
  await expect(guard.call(()=>new Promise<number>(()=>{}))).rejects.toBeInstanceOf(StoreStalledV1);
  began.push(Date.now());
  expect(guard.latchedSince()).toBeDefined();
  for(const end=Date.now()+8000;guard.state()!=="ok";){if(Date.now()>end)throw Error("Timed out");await guard.reachable();await Bun.sleep(10);}
 }
 expect(guard.state()).toBe("ok");
 expect(await guard.turn(async()=>1)).toEqual({status:"stalled"});
 const since=guard.latchedSince();
 expect(since).toBeDefined();expect(since!).toBeGreaterThanOrEqual(began[3]!-50);expect(since!).toBeLessThanOrEqual(Date.now());
});
''', "a guard latched by leaked calls")

# daemon loop: the bound applies to every latch
rp2 = os.path.join(M, "🔁️replica", "🟦️.ts")
once(rp2, 'if(!restart&&(guard.state()!=="ok"&&stuckAt-guard.since()>=stuckLimit||busySince!==undefined&&stuckAt-busySince>=stuckLimit)){restart=true;replica.say({event:"store-stuck",reason:guard.state(),seconds:Math.round(stuckLimit/1000)});}',
 'const latchedAt=guard.latchedSince();\n    if(!restart&&(latchedAt!==undefined&&stuckAt-latchedAt>=stuckLimit||busySince!==undefined&&stuckAt-busySince>=stuckLimit)){restart=true;replica.say({event:"store-stuck",reason:guard.state()==="ok"?"latched":guard.state(),seconds:Math.round(stuckLimit/1000)});}', "const latchedAt=guard.latchedSince()")
