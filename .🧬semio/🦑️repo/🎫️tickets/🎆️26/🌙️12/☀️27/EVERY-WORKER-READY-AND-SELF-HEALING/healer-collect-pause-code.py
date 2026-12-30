"""⏸️ Writes the disk-collection pause of the healer into healer-collect-pause-stage (run once, after healer-collect-pause-fixture.py). Never touches live."""
import os
H=os.path.expanduser('~/.local/share/semio/healer-collect-pause-stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🚑️healer/')
def edit(name,old,new):
    t=open(H+name,encoding='utf-8').read();assert t.count(old)==1,(name,old[:80],t.count(old));open(H+name,'w',encoding='utf-8').write(t.replace(old,new))
S='🧬️schema/🔣️.json'
edit(S,'"collect-disk": {"enabled": true, "cooldownMilliseconds": 3600000, "floorBytes": 25769803776},','"collect-disk": {"enabled": true, "cooldownMilliseconds": 3600000, "floorBytes": 25769803776, "emptyBelowBytes": 1073741824, "emptyPauseMaximumMilliseconds": 28800000, "emptyWakeBytes": 2147483648, "auditRows": 4000},')
edit(S,'        "heal.held": {','''        "heal.collect-paused": {"en": "{peer}: {count} disk collections in a row freed less than {limit} GiB (the last {freed} GiB, {free} GiB free after it); blocked by: {blocked}. Next try at {next}, after {hours} h, or {usual} h after the last one once {wake} GiB less are free.", "de": "{peer}: {count} Plattensammlungen in Folge haben weniger als {limit} GiB freigegeben (die letzte {freed} GiB, danach {free} GiB frei); blockiert durch: {blocked}. Nächster Versuch um {next}, nach {hours} h, oder {usual} h nach der letzten, sobald {wake} GiB weniger frei sind."},
        "heal.held": {''')
M='🟨️.mjs'
edit(M,'/** 🩺️ The plan of one round: for every assigned peer','''/** 🕳️ How many empty answers in a row a peer has after `collection` (`{failed, freedBytes, freeBeforeBytes, timedOut}`), given what was kept of the one before (`last`, `null` without one): an empty answer is a failed collection that freed less than `emptyBelowBytes`; a collection that freed more or reached the floor, timed out or did not run (no freed bytes) ends the row, and one that found at least `emptyWakeBytes` less free than the one before left starts a new row. A pure function shared with the Rust twin and the Python oracle through the fixture. */
export function healCollectInRowV1(last,collection,rule=healPolicyV1.actions["collect-disk"]){
 if(!collection.failed||collection.timedOut||!Number.isFinite(collection.freedBytes)||collection.freedBytes>=rule.emptyBelowBytes)return 0;
 const woke=Number.isFinite(last?.freeAfterBytes)&&Number.isFinite(collection.freeBeforeBytes)&&collection.freeBeforeBytes<=last.freeAfterBytes-rule.emptyWakeBytes;
 return (woke?0:last?.emptyInRow??0)+1;
}

/** ⏸️ The time from the start of the last disk collection of a peer to the next: the cool-down, doubled with every further empty answer in a row up to `emptyPauseMaximumMilliseconds`; the cool-down again once the peer has at least `emptyWakeBytes` less free than the last collection left. A pure function shared with the Rust twin and the Python oracle through the fixture. */
export function healCollectWaitV1(last,freeBytes,rule=healPolicyV1.actions["collect-disk"]){
 const usual=rule.cooldownMilliseconds;
 if(!last||last.emptyInRow<2||Number.isFinite(freeBytes)&&Number.isFinite(last.freeAfterBytes)&&freeBytes<=last.freeAfterBytes-rule.emptyWakeBytes)return usual;
 return Math.min(usual*2**(last.emptyInRow-1),rule.emptyPauseMaximumMilliseconds);
}

/** 🩺️ The plan of one round: for every assigned peer''')
edit(M,'that is allowed and out of its cool-down, at most','that is allowed and out of its cool-down (for `collect-disk` the wait of `healCollectWaitV1` over `input.collections`), at most')
edit(M,'  const chosen=candidates.find(candidate=>rule[candidate.action].enabled&&(input.history[`${target.origin}|${candidate.action}`]===undefined||input.nowMs-input.history[`${target.origin}|${candidate.action}`]>=rule[candidate.action].cooldownMilliseconds));',
'''  const wait=action=>action==="collect-disk"?healCollectWaitV1(input.collections?.[target.origin]??null,target.status?.diskFreeBytes??null,rule[action]):rule[action].cooldownMilliseconds;
  const chosen=candidates.find(candidate=>rule[candidate.action].enabled&&(input.history[`${target.origin}|${candidate.action}`]===undefined||input.nowMs-input.history[`${target.origin}|${candidate.action}`]>=wait(candidate.action)));''')
edit(M,'the steps that freed something and the four largest blockers. */','the steps that freed something, the four largest blockers and `timedOut` for a collection that was cut short. */')
edit(M,'blocked:(result.blocked??[]).slice(0,4).map(row=>({name:row.name,bytes:row.bytes,reason:row.reason}))};','blocked:(result.blocked??[]).slice(0,4).map(row=>({name:row.name,bytes:row.bytes,reason:row.reason})),...result.cancelled===true||(result.steps??[]).some(row=>row.note==="timed out")?{timedOut:true}:{}};')
edit(M,'and the last own refusal per peer and action (a refused action is audited once per cool-down, never started). */','the last own refusal per peer and action (a refused action is audited once per cool-down, never started), and per peer what its last ended disk collection left (`collections`, `CollectLast` of the schema), read with the starts of `collect-disk` from the longer tail `collect-disk.auditRows` so that a pause of hours outlives a busy audit. */')
edit(M,''' const history={},refused={};let hourCount=0;
 if(storeRoot!==undefined){
  let files=[];try{const audits=dirname(healStorePathsV1(storeRoot).audit("x"));files=readdirSync(audits).filter(name=>name.endsWith(".jsonl")).map(name=>join(audits,name));}catch{}
  for(const file of files)for(const row of read(file,auditRows))if(row.outcome==="started"&&Number.isFinite(row.atMs)&&(history[`${row.peer}|${row.action}`]===undefined||row.atMs>history[`${row.peer}|${row.action}`]))history[`${row.peer}|${row.action}`]=row.atMs;
 }
 for(const row of read(join(directory,"heal.jsonl"),2000)){if(row.outcome==="started"){if(history[`${row.peer}|${row.action}`]===undefined||row.atMs>history[`${row.peer}|${row.action}`])history[`${row.peer}|${row.action}`]=row.atMs;if(nowMs-row.atMs<3_600_000)hourCount++;}else if(row.outcome==="refused")refused[`${row.peer}|${row.action}`]=row.atMs;}
 return {history,hourCount,refused};
}''',''' const history={},refused={},ended={};let hourCount=0;
 const start=row=>{const key=`${row.peer}|${row.action}`;if(Number.isFinite(row.atMs)&&(history[key]===undefined||row.atMs>history[key]))history[key]=row.atMs;};
 const end=row=>{if(row.action==="collect-disk"&&(row.outcome==="done"||row.outcome==="failed")&&Number.isFinite(row.atMs)&&(ended[row.peer]===undefined||row.atMs>ended[row.peer].atMs))ended[row.peer]=row;};
 if(storeRoot!==undefined){
  let files=[];try{const audits=dirname(healStorePathsV1(storeRoot).audit("x"));files=readdirSync(audits).filter(name=>name.endsWith(".jsonl")).map(name=>join(audits,name));}catch{}
  const longer=healPolicyV1.actions["collect-disk"].auditRows;
  for(const file of files){
   const lines=read(file,Math.max(auditRows,longer));
   lines.forEach((row,index)=>{if(row.outcome==="started"&&(row.action==="collect-disk"||index>=lines.length-auditRows))start(row);end(row);});
  }
 }
 for(const row of read(join(directory,"heal.jsonl"),2000)){end(row);if(row.outcome==="started"){start(row);if(nowMs-row.atMs<3_600_000)hourCount++;}else if(row.outcome==="refused")refused[`${row.peer}|${row.action}`]=row.atMs;}
 const collections=Object.fromEntries(Object.entries(ended).map(([peer,row])=>[peer,{emptyInRow:row.detail?.emptyInRow??0,freeAfterBytes:(row.outcome==="done"?row.detail:row.detail?.collect)?.freeAfterBytes??null}]));
 return {history,hourCount,refused,collections};
}''')
edit(M,'const {history,hourCount,refused}=healHistoryV1(directory,nowMs,input.storeRoot),','const {history,hourCount,refused,collections}=healHistoryV1(directory,nowMs,input.storeRoot),')
edit(M,'if(input.dryRun!==true)healAuditV1(input.storeRoot,directory,row);rows.push(row);input.log?.(row);};\n const unmeshed','if(input.dryRun!==true)healAuditV1(input.storeRoot,directory,row);rows.push(row);input.log?.(row);return row;};\n const unmeshed')
edit(M,'const planned=healPlanV1({nowMs,pinned,pinnedBootVersion,hourCount,history,targets},policy);','const planned=healPlanV1({nowMs,pinned,pinnedBootVersion,hourCount,history,collections,targets},policy);')
edit(M,'  audit(step.peer,step.action,"started",reasonOf(step),{args:step.args,...step.state===undefined?{}:{state:step.state}});\n','  const started=audit(step.peer,step.action,"started",reasonOf(step),{args:step.args,...step.state===undefined?{}:{state:step.state}});\n')
edit(M,'    if(outcome.status!==0||outcome.answer?.ok!==true)throw Error(healCallFailureV1(outcome));\n    detail=outcome.answer.result;\n    const restart',
'''    if(outcome.status!==0||outcome.answer?.ok!==true)throw Object.assign(Error(healCallFailureV1(outcome)),step.action==="collect-disk"&&outcome.answer?.result?.reached===false?{collect:outcome.answer.result}:{});
    detail=outcome.answer.result;
    const restart''')
edit(M,'''  }catch(error){const failed=healNoticeV1("heal.failed",{peer:step.peer,action:step.action,error:String(error.message??error).slice(0,240)});audit(step.peer,step.action,"failed",failed,{reason:{en:failed.en.slice(0,400),de:failed.de.slice(0,400)},...step.action==="collect-disk"&&error.collect!==undefined?{collect:healCollectSummaryV1(error.collect)}:{}});}''',
'''  }catch(error){
   const failed=healNoticeV1("heal.failed",{peer:step.peer,action:step.action,error:String(error.message??error).slice(0,240)}),collect=step.action==="collect-disk"&&error.collect!==undefined?healCollectSummaryV1(error.collect):undefined,rule=policy.actions["collect-disk"];
   const inRow=collect===undefined?0:healCollectInRowV1(collections[step.peer]??null,{failed:true,freedBytes:collect.freedBytes,freeBeforeBytes:collect.freeBeforeBytes,timedOut:collect.timedOut===true},rule);
   audit(step.peer,step.action,"failed",failed,{reason:{en:failed.en.slice(0,400),de:failed.de.slice(0,400)},...collect===undefined?{}:{collect,emptyInRow:inRow}});
   if(inRow>=2){
    const wait=healCollectWaitV1({emptyInRow:inRow,freeAfterBytes:collect.freeAfterBytes},null,rule),untilMs=started.atMs+wait,gib=bytes=>Number.isFinite(bytes)?(bytes/1073741824).toFixed(1):"?";
    audit(step.peer,step.action,"held",healNoticeV1("heal.collect-paused",{peer:step.peer,count:inRow,limit:rule.emptyBelowBytes/1073741824,freed:gib(collect.freedBytes),free:gib(collect.freeAfterBytes),blocked:collect.blocked.slice(0,3).map(row=>`${row.name} ${gib(row.bytes)} GiB (${row.reason})`).join(", ")||"-",next:`${new Date(untilMs).toISOString().slice(0,16)}Z`,hours:wait/3_600_000,usual:rule.cooldownMilliseconds/3_600_000,wake:rule.emptyWakeBytes/1073741824}),{emptyInRow:inRow,untilMs});
   }
  }''')
D='🟨️.d.mts'
edit(D,'export function healPlanV1(input','''/** 🕳️ How many empty disk collections in a row a peer has after `collection`. */
export function healCollectInRowV1(last: HealRowV1 | null, collection: HealRowV1, rule?: HealRowV1): number;
/** ⏸️ The time from the start of the last disk collection of a peer to the next. */
export function healCollectWaitV1(last: HealRowV1 | null, freeBytes: number | null, rule?: HealRowV1): number;
export function healPlanV1(input''')
edit(D,'hourCount: number; refused: Readonly<Record<string, number>> }>;','hourCount: number; refused: Readonly<Record<string, number>>; collections: Readonly<Record<string, Readonly<{ emptyInRow: number; freeAfterBytes: number | null }>>> }>;')
P='🧪️tests/🐍️oracle/🐍️.py'
edit(P,'def plan(case):\n','''def in_row(last,c):
    rule=POLICY["actions"]["collect-disk"]
    if not c["failed"] or c["timedOut"] or c["freedBytes"] is None or c["freedBytes"]>=rule["emptyBelowBytes"]: return 0
    woke=last is not None and last["freeAfterBytes"] is not None and c["freeBeforeBytes"] is not None and last["freeAfterBytes"]-c["freeBeforeBytes"]>=rule["emptyWakeBytes"]
    return 1 if last is None or woke else last["emptyInRow"]+1

def wait(last,free):
    rule=POLICY["actions"]["collect-disk"];out=rule["cooldownMilliseconds"]
    if last is None or (free is not None and last["freeAfterBytes"] is not None and last["freeAfterBytes"]-free>=rule["emptyWakeBytes"]): return out
    for _ in range(1,last["emptyInRow"]):
        if out>=rule["emptyPauseMaximumMilliseconds"]: break
        out*=2
    return min(out,rule["emptyPauseMaximumMilliseconds"])

def plan(case):
''')
edit(P,'            last=case["history"].get(t["origin"]+"|"+action)\n            if rule[action]["enabled"] and (last is None or case["nowMs"]-last>=rule[action]["cooldownMilliseconds"]):',
'''            last=case["history"].get(t["origin"]+"|"+action)
            pause=wait(case.get("collections",{}).get(t["origin"]),(t["status"] or {}).get("diskFreeBytes")) if action=="collect-disk" else rule[action]["cooldownMilliseconds"]
            if rule[action]["enabled"] and (last is None or case["nowMs"]-last>=pause):''')
edit(P,'for case in FIXTURE["shapeRefused"]:','''for case in FIXTURE["collectWait"]:
    if wait(case["last"],case["freeBytes"])!=case["expectedWaitMilliseconds"]: failures.append("collectWait: "+case["name"])
for case in FIXTURE["collectInRow"]:
    if in_row(case["last"],case["collection"])!=case["expected"]: failures.append("collectInRow: "+case["name"])
for case in FIXTURE["shapeRefused"]:''')
edit(P,'plays the language-agnostic fixture (plan, lease verdict, rendezvous assignment)','plays the language-agnostic fixture (plan, pause of the disk collection, lease verdict, rendezvous assignment)')
R='🦀️.rs'
edit(R,'/// 🩺️ The plan of one round as','''/// 🕳️ The empty disk collections in a row after `collection`, as `healCollectInRowV1`; `rule` is the policy of `collect-disk`.
pub fn collect_in_row(last: &Value, collection: &Value, rule: &Value) -> i64 {
    let limit = |key: &str| rule[key].as_i64().unwrap_or(i64::MAX);
    let Some(freed) = collection["freedBytes"].as_i64() else { return 0 };
    if collection["failed"] != json!(true) || collection["timedOut"] == json!(true) || freed >= limit("emptyBelowBytes") { return 0; }
    let woke = last["freeAfterBytes"].as_i64().zip(collection["freeBeforeBytes"].as_i64()).is_some_and(|(after, before)| before <= after - limit("emptyWakeBytes"));
    if woke { 1 } else { last["emptyInRow"].as_i64().unwrap_or(0) + 1 }
}

/// ⏸️ The wait from the start of the last disk collection of a peer to the next, as `healCollectWaitV1`.
pub fn collect_wait(last: &Value, free: Option<i64>, rule: &Value) -> i64 {
    let limit = |key: &str| rule[key].as_i64().unwrap_or(i64::MAX);
    let (usual, row) = (limit("cooldownMilliseconds"), last["emptyInRow"].as_i64().unwrap_or(0));
    let woke = free.zip(last["freeAfterBytes"].as_i64()).is_some_and(|(free, after)| free <= after - limit("emptyWakeBytes"));
    if row < 2 || woke { return usual; }
    usual.saturating_mul(1_i64 << (row - 1).min(30)).min(limit("emptyPauseMaximumMilliseconds"))
}

/// 🩺️ The plan of one round as''')
edit(R,'input["history"][format!("{origin}|{action}")].as_i64().is_none_or(|last| now - last >= threshold(action, "cooldownMilliseconds"));',
'input["history"][format!("{origin}|{action}")].as_i64().is_none_or(|last| now - last >= if action == "collect-disk" { collect_wait(&input["collections"][origin.as_str()], target["status"]["diskFreeBytes"].as_i64(), &rule[action]) } else { threshold(action, "cooldownMilliseconds") });')
RT='🧪️tests/🦀️.rs'
edit(RT,'    for case in fixture["shapeRefused"]','''    let collect = &policy()["actions"]["collect-disk"];
    for case in fixture["collectWait"].as_array().unwrap() { assert_eq!(collect_wait(&case["last"], case["freeBytes"].as_i64(), collect), case["expectedWaitMilliseconds"].as_i64().unwrap(), "{}", case["name"]); }
    for case in fixture["collectInRow"].as_array().unwrap() { assert_eq!(collect_in_row(&case["last"], &case["collection"], collect), case["expected"].as_i64().unwrap(), "{}", case["name"]); }
    for case in fixture["shapeRefused"]''')
