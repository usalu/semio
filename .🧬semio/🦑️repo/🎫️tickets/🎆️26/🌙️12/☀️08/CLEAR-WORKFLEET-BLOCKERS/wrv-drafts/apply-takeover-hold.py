"""WRV round 7: the takeover hold of a running native daemon (dwell, quiet, rebaseline). Idempotent; every anchor asserted."""
import json,os
R="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/"
P=lambda *a:os.path.join(R,*a)
texts={}
def current(path):
    if path not in texts: texts[path]=open(path,encoding="utf-8").read()
    return texts[path]
def edit(path,old,new,marker=None):
    s=current(path)
    if (marker or new) in s: return
    assert s.count(old)==1,(path,old[:80],s.count(old))
    texts[path]=s.replace(old,new,1)
def edit_all(path,old,new,marker):
    s=current(path)
    if marker in s: return
    assert old in s,(path,old[:60])
    texts[path]=s.replace(old,new)

S=P("🔄️native","🧬️schema","🔣️.json")
edit(S,'"upgradeAfterMilliseconds": 120000,','"upgradeAfterMilliseconds": 120000, "takeoverDwellMilliseconds": 1800000, "takeoverQuietMilliseconds": 600000,','"takeoverDwellMilliseconds"')
edit(S,'    "UpgradeCase": {','''    "Hold": {
      "const": {"rebaseline": "a rebaseline marker is in force and the replica is not yet resynced", "dwell": "the running daemon is younger than takeoverDwellMilliseconds", "quiet": "the newest record is younger than takeoverQuietMilliseconds"},
      "description": "EN: Why a running native daemon does not hand over to a newer published binary yet (`HoldCase` of the fixture), checked in this order: `rebaseline` (a receive-only catch-up must never be interrupted by a reload), `dwell` (a daemon runs at least `takeoverDwellMilliseconds` before it hands over, so a burst of publications cannot restart it over and over) and `quiet` (the newest record stands unchanged for `takeoverQuietMilliseconds`, so only a binary that stayed newest is taken, never every intermediate one). No reason means the takeover may proceed. A daemon that is not running (boot stage before its start) is never held. DE: Warum ein laufender nativer Daemon noch nicht an eine neuere veröffentlichte Binärdatei übergibt: Neubasierung läuft, Mindestlaufzeit nicht erreicht oder neueste Veröffentlichung noch nicht ruhig."
    },
    "HoldCase": {
      "type": "object",
      "required": ["name", "nowMs", "uptimeMs", "topPublishedAtMs", "rebaselining", "expect"],
      "additionalProperties": false,
      "properties": {
        "name": {"type": "string"},
        "nowMs": {"type": "integer"},
        "uptimeMs": {"type": "integer"},
        "topPublishedAtMs": {"type": "integer"},
        "rebaselining": {"type": "boolean"},
        "expect": {"type": ["string", "null"], "enum": ["rebaseline", "dwell", "quiet", null]}
      }
    },
    "UpgradeCase": {''','"HoldCase": {')
edit(S,'"required": ["targets", "digests", "upgrade", "bootstrap"],','"required": ["targets", "digests", "upgrade", "hold", "bootstrap"],','"upgrade", "hold", "bootstrap"')
edit(S,'        "upgrade": {"type": "array", "items": {"$ref": "#/definitions/UpgradeCase"}},','        "upgrade": {"type": "array", "items": {"$ref": "#/definitions/UpgradeCase"}},\n        "hold": {"type": "array", "items": {"$ref": "#/definitions/HoldCase"}},','"hold": {"type": "array"')

F=P("🔄️native","🧪️tests","🧫️fixtures","🔣️.json")
d=json.loads(current(F))
if "hold" not in d:
    def row(name,uptime,age,rebase,expect,now=10_000_000): return {"name":name,"nowMs":now,"uptimeMs":uptime,"topPublishedAtMs":now-age,"rebaselining":rebase,"expect":expect}
    d["hold"]=[
     row("a daemon that ran long enough and a record that stood quiet takes over",3_600_000,3_600_000,False,None),
     row("a daemon younger than the dwell holds",1_799_999,3_600_000,False,"dwell"),
     row("a daemon exactly at the dwell may take over",1_800_000,3_600_000,False,None),
     row("a record younger than the quiet window holds",3_600_000,599_999,False,"quiet"),
     row("a record exactly at the quiet window may be taken",3_600_000,600_000,False,None),
     row("a rebaseline holds before everything else",0,0,True,"rebaseline"),
     row("a rebaseline holds an old daemon and an old record too",9_000_000,9_000_000,True,"rebaseline"),
     row("the dwell is named before the quiet window",10,10,False,"dwell"),
    ]
    texts[F]=json.dumps(d,indent=2,ensure_ascii=False)+"\n"

J=P("🥾️entry","🟨️.mjs")
edit(J,'/** 🛰️ The takeover of a newer published native binary by a running native daemon,','''/** 🧯️ Why a running native daemon does not hand over to a newer published binary yet (`Hold` of the native schema, twin of `upgrade_hold`): `rebaseline` while a receive-only catch-up runs, `dwell` while the daemon is younger than `takeoverDwellMilliseconds`, `quiet` while the newest record is younger than `takeoverQuietMilliseconds`, else `null`.
 * @see ../../🔄️native/🧪️tests/🧫️fixtures/🔣️.json `hold` */
export function nativeUpgradeHoldV1({uptimeMs,topPublishedAtMs,rebaselining,nowMs},policy=nativePublicationV1){
 if(rebaselining)return "rebaseline";
 if(uptimeMs<policy.takeoverDwellMilliseconds)return "dwell";
 if(nowMs-topPublishedAtMs<policy.takeoverQuietMilliseconds)return "quiet";
 return null;
}

/** 🔎️ Whether the worktree is in a receive-only rebaseline that is not yet resynced (`boot/rebaseline.json` without `boot/resynced.json`). */
export const rebaseliningV1=worktree=>existsSync(join(worktree,".cache","f","boot","rebaseline.json"))&&!existsSync(join(worktree,".cache","f","boot","resynced.json"));

/** 🛰️ The takeover of a newer published native binary by a running native daemon,''','export function nativeUpgradeHoldV1')
edit(J,'function takeoverV1(context,launched){','function takeoverV1(context,launched,startedAt){','function takeoverV1(context,launched,startedAt)')
edit(J,' upgradeNativeFromStoreV1(context.entry,store,environment,context.limits,context.say).then(result=>{\n  if(result.action==="staged")box.staged=true;',' upgradeNativeFromStoreV1(context.entry,store,environment,context.limits,context.say,Date.now(),{uptimeMs:Date.now()-startedAt,rebaselining:rebaseliningV1(context.worktree)}).then(result=>{\n  if(result.action==="staged")box.staged=true;','{uptimeMs:Date.now()-startedAt,rebaselining:rebaseliningV1(context.worktree)}')
edit(J,'takeoverV1(context,launched)){switching=true;say("A newer native binary','takeoverV1(context,launched,startedAt)){switching=true;say("A newer native binary','takeoverV1(context,launched,startedAt)){switching')
edit(J,'export async function upgradeNativeFromStoreV1(entry,store,environment,limits,say=()=>{},nowMs=Date.now()){','export async function upgradeNativeFromStoreV1(entry,store,environment,limits,say=()=>{},nowMs=Date.now(),hold=undefined){','nowMs=Date.now(),hold=undefined')
edit(J,' if(verdict.action!=="stage")return {action:verdict.action,digest:null};\n const row=records.find(item=>item.sha256===verdict.sha256),',''' if(verdict.action!=="stage")return {action:verdict.action,digest:null};
 const top=records.find(item=>item.sha256===verdict.sha256),reason=hold===undefined?null:nativeUpgradeHoldV1({uptimeMs:hold.uptimeMs,topPublishedAtMs:top.publishedAtMs,rebaselining:hold.rebaselining,nowMs});
 if(reason!==null)return {action:"held",digest:null,reason};
 const row=records.find(item=>item.sha256===verdict.sha256),''','const top=records.find(item=>item.sha256===verdict.sha256),reason=hold')

T=P("🥾️entry","🧪️tests","🟦️.ts")
edit(T,' expect(nativeUpgradeV1({records,installed:row.installed,target:row.target,nowMs:row.nowMs}),row.name).toEqual({action:row.expect.action as "none"|"current"|"stage",sha256:row.expect.sha256});\n }\n});',' expect(nativeUpgradeV1({records,installed:row.installed,target:row.target,nowMs:row.nowMs}),row.name).toEqual({action:row.expect.action as "none"|"current"|"stage",sha256:row.expect.sha256});\n }\n for(const row of nativeFixture.hold)expect(nativeUpgradeHoldV1(row),row.name).toBe(row.expect);\n});','nativeUpgradeHoldV1(row),row.name')
edit(T,'import {bootChannelPolicyV1,','import {nativeUpgradeHoldV1,rebaseliningV1,bootChannelPolicyV1,','import {nativeUpgradeHoldV1,')
BEH='''
test("a running daemon is held while a rebaseline runs, before its dwell and before the newest record stood quiet, and takes over only after all three",async()=>{
 const box=sandbox("upgrade-hold",{store:true}),limits={...limitsV1({}),gateMs:20_000},environment=cleanEnvironment(),counter=join(box.base,"calls.txt"),file=join(box.entry,"native","repo"),source=join(box.base,"binary");
 const sources="b".repeat(64),body=reporting(sources,counter,"# published"),old=reporting(null,counter,"# old");
 writeFileSync(source,old);
 expect((await stageNativeV1(box.entry,source,environment,limits)).action).toBe("staged");
 const installedAt=Math.floor(statSync(file).mtimeMs),published=installedAt+10_000,dwell=nativePublicationV1.takeoverDwellMilliseconds,quiet=nativePublicationV1.takeoverQuietMilliseconds;
 writeFileSync(source,body);
 expect(publishNativeV1(box.store,source,{sourceDigest:sources,publisher:"g1-m01",nowMs:published})).toBe(true);
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet,{uptimeMs:dwell,rebaselining:true})).toEqual({action:"held",digest:null,reason:"rebaseline"});
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet,{uptimeMs:dwell-1,rebaselining:false})).toEqual({action:"held",digest:null,reason:"dwell"});
 expect(await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet-1,{uptimeMs:dwell,rebaselining:false})).toEqual({action:"held",digest:null,reason:"quiet"});
 expect(readFileSync(file,"utf8")).toBe(old);
 expect((await upgradeNativeFromStoreV1(box.entry,box.store,environment,limits,undefined,published+quiet,{uptimeMs:dwell,rebaselining:false})).action).toBe("staged");
 expect(readFileSync(file,"utf8")).toBe(body);
});

test("a worktree is rebaselining while its marker exists and it is not yet resynced",()=>{
 const worktree=join(sandbox("rebaselining",{store:true}).base,"tree");
 mkdirSync(join(worktree,".cache","f","boot"),{recursive:true});
 expect(rebaseliningV1(worktree)).toBe(false);
 writeFileSync(join(worktree,".cache","f","boot","rebaseline.json"),"{}");expect(rebaseliningV1(worktree)).toBe(true);
 writeFileSync(join(worktree,".cache","f","boot","resynced.json"),"{}");expect(rebaseliningV1(worktree)).toBe(false);
});
'''
tt=current(T)
if "a running daemon is held while a rebaseline runs" not in tt: texts[T]=tt.rstrip("\n")+"\n"+BEH

PUB=P("🔄️native","📤️publication","🦀️.rs")
edit(PUB,'/// 🔧️ The installed binary of `entry` as the rule needs it.','''/// 🧯️ Why a running native daemon does not hand over to a newer published binary yet (`Hold` of the schema, twin of `nativeUpgradeHoldV1`): `rebaseline`, `dwell` or `quiet`, in this order; `None` lets the takeover proceed.
/// @see ../../🧪️tests/🧫️fixtures/🔣️.json `hold`
pub fn upgrade_hold(uptime_ms: u64, top_published_ms: u64, rebaselining: bool, now: u64) -> Option<&'static str> {
    if rebaselining { return Some("rebaseline"); }
    if uptime_ms < policy_number("takeoverDwellMilliseconds") { return Some("dwell"); }
    if now.saturating_sub(top_published_ms) < policy_number("takeoverQuietMilliseconds") { return Some("quiet"); }
    None
}

/// 🐢️ How long a running daemon has run and whether its worktree is in a rebaseline, as the takeover hold needs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hold { pub uptime_ms: u64, pub rebaselining: bool }

/// 🔧️ The installed binary of `entry` as the rule needs it.''','pub fn upgrade_hold(')
edit(PUB,'pub fn upgrade_from_store(entry: &Path, store: &Path, target: &str, now: u64, check: &dyn Fn(&Path) -> Result<Option<String>, String>) -> Result<Option<String>, String> {','pub fn upgrade_from_store(entry: &Path, store: &Path, target: &str, now: u64, hold: Option<Hold>, check: &dyn Fn(&Path) -> Result<Option<String>, String>) -> Result<Option<String>, String> {','hold: Option<Hold>, check')
edit(PUB,'    let record = held.iter().find(|record| record.sha256 == sha).ok_or("the record vanished")?;\n    let file = record.directory.join(binary_name());','    let record = held.iter().find(|record| record.sha256 == sha).ok_or("the record vanished")?;\n    if let Some(hold) = hold { if upgrade_hold(hold.uptime_ms, record.published_ms, hold.rebaselining, now).is_some() { return Ok(None); } }\n    let file = record.directory.join(binary_name());','if let Some(hold) = hold { if upgrade_hold')
NAT=P("🔄️native","🦀️.rs")
edit(NAT,'upgrade, upgrade_from_store, Installed,','upgrade, upgrade_from_store, upgrade_hold, Hold, Installed,','upgrade_hold, Hold, Installed')
SUP=P("🏃️daemon","🛟️supervise","🦀️.rs")
edit(SUP,'let (entry_dir, store, limit, (sender, receiver)) = (self.config.entry.clone().unwrap_or_default(), self.store.clone(), Duration::from_millis(self.config.timing.self_check), channel());','let (entry_dir, store, limit, (sender, receiver)) = (self.config.entry.clone().unwrap_or_default(), self.store.clone(), Duration::from_millis(self.config.timing.self_check), channel());\n            let hold = semio_framework_replica_native::Hold { uptime_ms: now.saturating_sub(self.boot_ms), rebaselining: self.worktree.join(".cache/f/boot/rebaseline.json").exists() && !self.worktree.join(".cache/f/boot/resynced.json").exists() };','let hold = semio_framework_replica_native::Hold')
edit(SUP,'&semio_framework_replica_native::target(), now, &|file| check_digest(file, limit, &|| false)))','&semio_framework_replica_native::target(), now, Some(hold), &|file| check_digest(file, limit, &|| false)))','now, Some(hold), &')
PT=P("🔄️native","📤️publication","🧪️tests","🦀️.rs")
s=current(PT)
if "hold: Option" not in s and "None, &|" not in s:
    import re
    s2=re.sub(r'(upgrade_from_store\(&entry, ?&store, ?[^,]+, ?[^,]+,) ?&\|',r'\1 None, &|',s)
    s2=re.sub(r'(upgrade_from_store\(&entry,&store,[^,]+,[^,]+,)&\|',r'\1None,&|',s2)
    texts[PT]=s2
edit(PT,'#[test]\nfn a_published_binary_is_listed_once','''#[test]
fn a_running_daemon_is_held_as_the_shared_hold_vectors_say() {
    let fixture: Value = serde_json::from_str(include_str!("../../🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["hold"].as_array().unwrap() {
        let held = upgrade_hold(row["uptimeMs"].as_u64().unwrap(), row["topPublishedAtMs"].as_u64().unwrap(), row["rebaselining"].as_bool().unwrap(), row["nowMs"].as_u64().unwrap());
        assert_eq!(held, row["expect"].as_str(), "{}", row["name"]);
    }
}

#[test]
fn a_published_binary_is_listed_once''','fn a_running_daemon_is_held_as_the_shared')
PY=P("🔄️native","🧪️tests","🐍️.py")
edit(PY,'for case in fixture["upgrade"]:','''POLICY = schema["definitions"]["Publication"]["const"]
def hold(case):
    if case["rebaselining"]: return "rebaseline"
    if case["uptimeMs"]<POLICY["takeoverDwellMilliseconds"]: return "dwell"
    if case["nowMs"]-case["topPublishedAtMs"]<POLICY["takeoverQuietMilliseconds"]: return "quiet"
    return None
for case in fixture["hold"]:
    assert hold(case)==case["expect"], case["name"]
for case in fixture["upgrade"]:''','def hold(case)')
changed=[p for p,t in texts.items() if open(p,encoding="utf-8").read()!=t]
for p in changed: open(p,"w",encoding="utf-8").write(texts[p])
print("changed",len(changed),[os.path.basename(os.path.dirname(p))+"/"+os.path.basename(p) for p in changed])
