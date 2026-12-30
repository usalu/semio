"""🧩 Generate a combined observation and caller-wiring review patch."""

import difflib
import hashlib
import json
from pathlib import Path

ticket = Path(__file__).parent
producer = ticket / 'converge-observation-patch.py'
script = producer.read_text().split('parts, digests = [], {}', 1)[0]
scope = {'__file__': str(producer)}
exec(compile(script, str(producer), 'exec'), scope)
changes = scope['changes']
converge_root = scope['root']
repo = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica')

def change(path, old, new):
    if path not in changes:
        raw = path.read_bytes(); changes[path] = [raw, raw.decode()]
    text = changes[path][1]
    if text.count(old) != 1: raise ValueError(f'{path}: expected one occurrence of {old!r}, found {text.count(old)}')
    changes[path][1] = text.replace(old, new, 1)

rust = converge_root / '🦀️.rs'
needle = 'pub enum Observation { Held, Incomplete, Ready }'
change(rust, needle, needle + '''

/// 🔎 Requires a fresh settled origin row and an independently complete local turn.
pub fn observation_of(report: &Value, origin: &str, held: bool, local_ready: bool) -> Observation {
    if held { return Observation::Held; }
    let row = report["rows"].as_array().and_then(|rows| rows.iter().find(|row| row["originId"] == origin));
    if !local_ready || !row.is_some_and(|row| row["fresh"] == true && row["settled"] == true && (row["verdict"] == "ok" || (row["verdict"] == "diverged" && row["differs"].as_array().is_some_and(|fields| !fields.is_empty() && fields.iter().all(Value::is_string))))) { return Observation::Incomplete; }
    Observation::Ready
}''')
change(rust, 'judgement: Judgement, cleared: Option<Cleared> }', 'judgement: Judgement, cleared: Option<Cleared>, observation: Observation }')
change(rust, 'judgement: Judgement::default(), cleared: None }', 'judgement: Judgement::default(), cleared: None, observation: Observation::Incomplete }')
change(rust, '    fn origin(&self) -> String;\n', '    fn origin(&self) -> String;\n    /// 🔒️ Whether the durable hold currently prevents a convergence claim.\n    fn held(&self) -> bool;\n    /// 🛂️ Whether fresh authority covers only verified repository-managed rules.\n    fn allow_managed_clear(&self) -> bool;\n')
needle = '    /// 🪪️ The record stated last.\n'
change(rust, needle, '    /// 🔭️ Records the current bounded local and fleet observation.\n    pub fn observe(&mut self, observation: Observation) { self.observation = observation; }\n'+needle)
change(rust, '    fn publish(&mut self, next: Record) {\n        let changed', '''    fn publish(&mut self, mut next: Record) {
        let rows: Vec<PlanRow> = next.items.iter().map(|item| PlanRow { remedy: item.remedy.clone(), auto: item.auto, fields: item.fields.clone() }).collect();
        let unknown = self.judgement.fields.iter().any(|field| !rows.iter().any(|row| row.fields.contains(field)));
        next.status = observed_status(&rows, next.items.iter().any(|item| item.healed), if self.ports.held() { Observation::Held } else { self.observation }, unknown);
        let changed''')
change(rust, '    fn clear(&mut self) {\n        let Ok(Some(found))', '    fn clear(&mut self) {\n        if self.observation != Observation::Ready || self.ports.held() || !self.ports.allow_managed_clear() { return; }\n        let Ok(Some(found))')
change(rust, '        self.tended_at = Some(now);\n        self.clear();', '        self.tended_at = Some(now);\n        if self.observation == Observation::Ready { self.observation = Observation::Incomplete; }\n        self.clear();')
change(rust, '            let next = record(&self.ports.origin(), now, &Judgement { fields, refused: self.judgement.refused.clone() }, Some(&cleared));', '            let shown = if self.observation == Observation::Ready && !self.ports.held() && self.ports.allow_managed_clear() { Some(&cleared) } else { None };\n            let next = record(&self.ports.origin(), now, &Judgement { fields, refused: self.judgement.refused.clone() }, shown);')
change(rust, '        let next = record(&self.ports.origin(), self.ports.now(), &judged, self.cleared.as_ref());\n        if next.items', '''        let allowed = self.observation == Observation::Ready && !self.ports.held() && self.ports.allow_managed_clear();
        let mut next = record(&self.ports.origin(), self.ports.now(), &judged, if allowed { self.cleared.as_ref() } else { None });
        let rows: Vec<PlanRow> = next.items.iter().map(|item| PlanRow { remedy: item.remedy.clone(), auto: item.auto, fields: item.fields.clone() }).collect();
        let unknown = judged.fields.iter().any(|field| !rows.iter().any(|row| row.fields.contains(field)));
        next.status = observed_status(&rows, next.items.iter().any(|item| item.healed), if self.ports.held() { Observation::Held } else { self.observation }, unknown);
        if allowed && next.items''')
rust_test = converge_root / '🧪️tests/🦀️.rs'
change(rust_test, '    fn origin(&self) -> String { "g1-m06".into() }\n', '    fn origin(&self) -> String { "g1-m06".into() }\n    fn held(&self) -> bool { false }\n    fn allow_managed_clear(&self) -> bool { true }\n')
change(rust_test, '    (Converge::new(Fake(shared.clone())), shared)', '    let mut converge = Converge::new(Fake(shared.clone()));\n    converge.observe(Observation::Ready);\n    (converge, shared)')
changes[rust_test][1] += '''
#[test]
fn held_judge_and_tend_do_not_clear_or_emit_converged() {
    struct HeldPorts(Rc<RefCell<(u64, Vec<Event>)>>);
    impl Ports for HeldPorts {
        fn origin(&self) -> String { "g1-m06".into() }
        fn now(&self) -> u64 { NOW }
        fn held(&self) -> bool { true }
        fn allow_managed_clear(&self) -> bool { true }
        fn clear(&mut self) -> Result<Option<Cleared>, String> { self.0.borrow_mut().0 += 1; Ok(Some(rules())) }
        fn publish(&mut self, _: &Record) -> Result<(), String> { Ok(()) }
        fn say(&mut self, event: Event) { self.0.borrow_mut().1.push(event); }
    }
    let shared = Rc::new(RefCell::new((0, Vec::new())));
    let mut converge = Converge::new(HeldPorts(shared.clone()));
    converge.observe(Observation::Held);
    let record = converge.judge(judged(&["guards.infoExclude"]));
    converge.tend(true);
    assert_eq!(record.status, "held");
    assert!(!record.items.is_empty() && record.items.iter().all(|item| !item.healed));
    assert_eq!(shared.borrow().0, 0);
    assert!(shared.borrow().1.iter().all(|event| event.reason != "converged"));
}
'''
fleet = repo / '🏃️daemon/🛡️fleet/🦀️.rs'
change(fleet, '{clear_info_exclude, judgement_of, write,', '{judgement_of, write,')
change(fleet, '    fn clear(&mut self) -> Result<Option<Cleared>, String> { Ok(clear_info_exclude(&self.worktree)) }', '    fn clear(&mut self) -> Result<Option<Cleared>, String> { Ok(None) }')
change(fleet, '    fn origin(&self) -> String { self.origin.clone() }\n', '    fn origin(&self) -> String { self.origin.clone() }\n    fn held(&self) -> bool { semio_framework_replica_engine_base::publication_held(&self.worktree) }\n    fn allow_managed_clear(&self) -> bool { false }\n')
needle = '            self.converge.judge(judgement_of(&report, &self.origin, self.attester.pending()));'
change(fleet, needle, '''            let held = semio_framework_replica_engine_base::publication_held(&self.converge.ports().worktree);
            let local_ready = work.snapshot.sync && !work.snapshot.busy && work.snapshot.incoming == 0 && work.snapshot.checkout == 0 && work.snapshot.publish_ground.as_deref() == Some("ok");
            let observation = semio_framework_replica_converge::observation_of(&report, &self.origin, held, local_ready);
            self.converge.observe(observation);
            self.converge.judge(judgement_of(&report, &self.origin, self.attester.pending()));''')
ts = converge_root / '🟦️.ts'
change(ts, ' origin:string;\n now:()=>number;', ' origin:string;\n held:()=>boolean;\n allowManagedClear:()=>boolean;\n now:()=>number;')
change(ts, 'judge(judgement:ConvergeJudgementV1):Promise<ConvergeRecordV1>', 'judge(judgement:ConvergeJudgementV1,observation:ConvergeObservationV1):Promise<ConvergeRecordV1>')
change(ts, 'judgement:ConvergeJudgementV1={fields:[],refused:null},cleared:ConvergeCleared|null=null', 'judgement:ConvergeJudgementV1={fields:[],refused:null},observation:ConvergeObservationV1="incomplete",cleared:ConvergeCleared|null=null')
change(ts, ' const publish=async(next:ConvergeRecordV1):Promise<void>=>{\n  const changed', ''' const publish=async(input:ConvergeRecordV1):Promise<void>=>{
  const rows=input.items.map(item=>({remedy:item.remedy,auto:item.auto,fields:item.fields}));
  const unknown=judgement.fields.some(field=>!rows.some(row=>row.fields.includes(field)));
  const held=(()=>{try{return ports.held()!==false;}catch{return true;}})();
  const next=Object.freeze({...input,status:convergeObservedStatusV1(rows,input.items.some(item=>item.healed),held?"held":observation,unknown)});
  const changed''')
change(ts, ' const clear=async():Promise<void>=>{\n  let found', ' const canClear=():boolean=>{try{return observation==="ready"&&ports.held()===false&&ports.allowManagedClear()===true;}catch{return false;}};\n const clear=async():Promise<void>=>{\n  if(!canClear())return;\n  let found')
change(ts, '   await clear();\n   if(cleared!==null)await publish(convergeRecordV1(', '   if(observation==="ready")observation="incomplete";\n   await clear();\n   if(cleared!==null)await publish(convergeRecordV1(')
change(ts, '  judge:judged=>run(async()=>{\n   judgement=judged;', '  judge:(judged,observed)=>run(async()=>{\n   judgement=judged;observation=observed;')
change(ts, '   const record=convergeRecordV1(ports.origin,ports.now(),judged,cleared);', '''   const allowed=canClear();
   const raw=convergeRecordV1(ports.origin,ports.now(),judged,allowed?cleared:null);
   const rows=raw.items.map(item=>({remedy:item.remedy,auto:item.auto,fields:item.fields}));
   const unknown=judged.fields.some(field=>!rows.some(row=>row.fields.includes(field)));
   const held=(()=>{try{return ports.held()!==false;}catch{return true;}})();
   const record=Object.freeze({...raw,status:convergeObservedStatusV1(rows,raw.items.some(item=>item.healed),held?"held":observation,unknown)});''')
change(ts, '   if(record.items.every(item=>!item.healed))cleared=null;', '   if(allowed&&record.items.every(item=>!item.healed))cleared=null;')
ts_test = converge_root / '🧪️tests/🟦️.ts'
test_text = changes[ts_test][1]
test_text = test_text.replace('createConvergeV1({', 'createConvergeV1({held:()=>false,allowManagedClear:()=>true,')
positions = []
start = 0
while True:
    found = test_text.find('.judge(', start)
    if found < 0: break
    at = found + len('.judge(')
    depth, quote, escape = 1, None, False
    while at < len(test_text) and depth:
        char = test_text[at]
        if quote:
            if escape: escape = False
            elif char == '\\': escape = True
            elif char == quote: quote = None
        elif char in ('"', "'", '`'): quote = char
        elif char == '(': depth += 1
        elif char == ')': depth -= 1
        at += 1
    if depth: raise ValueError('unterminated test judge call')
    positions.append(at - 1)
    start = at
for at in reversed(positions): test_text = test_text[:at] + ',"ready"' + test_text[at:]
changes[ts_test][1] = test_text
changes[ts_test][1] += '''
test("held judge and tend never clear or emit converged",async()=>{
 let clears=0;const said:ConvergeEventV1[]=[];
 const converge=createConvergeV1({origin:"g1-m06",now:()=>NOW,held:()=>true,allowManagedClear:()=>true,clear:async()=>{clears++;return RULES;},publish:async()=>{},say:event=>said.push(event)});
 const record=await converge.judge({fields:["guards.infoExclude"],refused:null},"held");
 await converge.tend(true);
 expect(clears).toBe(0);expect(record.status).toBe("held");expect(record.items.length).toBeGreaterThan(0);expect(record.items.every(item=>!item.healed)).toBe(true);expect(said.some(event=>event.reason==="converged")).toBe(false);
});
'''
needle = 'export function convergeJudgementOfV1(report:FleetReportV1'
pos = changes[ts][1].index(needle)
insert = '''/** 🔎 Requires a fresh settled origin row and independently complete local state. */
export function convergeObservationOfV1(report:FleetReportV1,originId:string,held:boolean,localReady:boolean):ConvergeObservationV1{
 if(held)return "held";
 const row=report.rows.find(item=>item.originId===originId);
 return localReady&&row?.fresh===true&&row.settled===true&&(row.verdict==="ok"||(row.verdict==="diverged"&&Array.isArray(row.differs)&&row.differs.length>0&&row.differs.every(field=>typeof field==="string")))?"ready":"incomplete";
}

'''
changes[ts][1] = changes[ts][1][:pos] + insert + changes[ts][1][pos:]
daemon = repo / '🟦️.ts'
change(daemon, ',clearInfoExcludeV1}', '}')
change(daemon, 'clear:()=>clearInfoExcludeV1(settings.worktree)', 'clear:async()=>null')
change(daemon, 'import {convergeJudgementOfV1,createConvergeV1,', 'import {convergeJudgementOfV1,convergeObservationOfV1,createConvergeV1,')
change(daemon, ' const converge=createConvergeV1({origin:settings.originId,', ''' const convergeHeld=():boolean=>{
   try{lstatSync(join(settings.worktree,".cache","f","publication-hold-fence.json"));return true;}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")return true;}
   return publicationHoldV1(settings.worktree);
  };
  const converge=createConvergeV1({held:convergeHeld,allowManagedClear:()=>false,origin:settings.originId,''')
change(daemon, '  void converge.judge(convergeJudgementOfV1(report,settings.originId,attester.pending())).catch(()=>{});', '''  const localReady=syncOn&&!parked&&!recovering&&!outage&&!full&&walk===undefined&&walked===undefined&&heldPass===undefined&&!rebaselineActiveV1(replica)&&replica.queue.size===0&&publishGroundV1(replica)==="ok";
   const observation=convergeObservationOfV1(report,settings.originId,convergeHeld(),localReady);
   void converge.judge(convergeJudgementOfV1(report,settings.originId,attester.pending()),observation).catch(()=>{});''')

fixture = converge_root / '🧪️tests/🧫️fixtures/held-observation.json'
if fixture.exists(): raise ValueError('fixture already exists')
parts, digests = [], {}
for path, (before, after) in changes.items():
    if path.read_bytes() != before: raise ValueError(f'source changed: {path}')
    digests[str(path)] = hashlib.sha256(before).hexdigest()
    parts.extend(difflib.unified_diff(before.decode().splitlines(keepends=True), after.splitlines(keepends=True), fromfile='a/'+str(path), tofile='b/'+str(path)))
extra = (ticket / 'converge-observation.cases.json').read_text()
parts.extend(difflib.unified_diff([], extra.splitlines(keepends=True), fromfile='/dev/null', tofile='b/'+str(fixture)))
out = ticket / '🗑️generated'
(out / 'converge-wired.patch').write_text(''.join(parts))
(out / 'converge-wired-base.json').write_text(json.dumps(digests, ensure_ascii=False, indent=2)+'\n')
print('convergence wiring review patch generated')
