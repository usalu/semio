import difflib
from pathlib import Path

base = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")
ticket = Path(__file__).parent
changes = {}

def edit(path, replacements):
    original = path.read_text()
    changed = original
    for old, new in replacements:
        assert changed.count(old) == 1, (str(path), old[:100], changed.count(old))
        changed = changed.replace(old, new, 1)
    changes[str(path)] = (original, changed)

schema = base / "🧬️schema/🔣️.json"
edit(schema, [
    ('        "waitingBudget",\n', '        "waitingBudget",\n        "waitingLane",\n        "waitingPressure",\n'),
    ('        "waitingBudget": {\n          "type": "string"\n        },', '        "waitingBudget": {\n          "type": "string"\n        },\n        "waitingLane": {\n          "type": "string"\n        },\n        "waitingPressure": {\n          "type": "string"\n        },'),
    ('          "waitingBudget": " - {megabytes} MB unavailable under the managed budget",', '          "waitingBudget": " - {megabytes} MB unavailable under the managed budget",\n          "waitingLane": " - {megabytes} MB kept for small requests",\n          "waitingPressure": " - {megabytes} MB charged for memory pressure",'),
    ('          "waitingBudget": " - {megabytes} MB im verwalteten Budget nicht verfügbar",', '          "waitingBudget": " - {megabytes} MB im verwalteten Budget nicht verfügbar",\n          "waitingLane": " - {megabytes} MB für kleine Anfragen vorbehalten",\n          "waitingPressure": " - {megabytes} MB für Speicherdruck angerechnet",'),
])

ts_decision = base / "📏️decision/🟦️.ts"
edit(ts_decision, [('function evaluateWithoutLaneV1(', '''export function hostWaitAdjustmentsV1(policy:HostCapacityPolicyV1,host:HostSampleV1,ledger:readonly HostGrantV1[],waiters:readonly HostWaiterV1[]):Readonly<{lane:number;pressure:number}>{
 const heavy=hostLightLaneV1(policy,host,ledger.filter(row=>row.nestedIn===undefined),hostInstallTopV1(waiters))?.host??host,adjusted=admissionHostV1(policy,heavy);
 return Object.freeze({lane:host.availableMegabytes-heavy.availableMegabytes,pressure:heavy.availableMegabytes-adjusted.availableMegabytes});
}

function evaluateWithoutLaneV1(''')])

ts_gate = base / "🎫️gate/🟦️.ts"
edit(ts_gate, [
    ('before.reduce((sum,row)=>sum+row.reservedMegabytes,0)', 'before.reduce((sum,row)=>sum+(row.reason==="light-lane"?0:row.reservedMegabytes),0)'),
    ('describeHostReasonV1,evaluateHostCapacityV1,', 'describeHostReasonV1,evaluateHostCapacityV1,hostWaitAdjustmentsV1,'),
    (' const budget=evaluation.binding==="budget"?formatHostCapacityV1(language,"waitingBudget",{megabytes:host.availableMegabytes-evaluation.floorMegabytes-evaluation.unrealizedMegabytes-evaluation.headroomMegabytes}):"";', ''' const {lane,pressure}=hostWaitAdjustmentsV1(policy,host,ledger,waiters);
 const budget=(lane>0?formatHostCapacityV1(language,"waitingLane",{megabytes:lane}):"")+(pressure>0?formatHostCapacityV1(language,"waitingPressure",{megabytes:pressure}):"")+(evaluation.binding==="budget"?formatHostCapacityV1(language,"waitingBudget",{megabytes:host.availableMegabytes-lane-pressure-evaluation.floorMegabytes-evaluation.unrealizedMegabytes-evaluation.headroomMegabytes}):"");'''),
])

rs_decision = base / "📏️decision/🦀️.rs"
edit(rs_decision, [('/// 🧮️ Applies the complete deterministic admission policy to a host sample and roster.', '''/// 📏️ Replays the admission sample transformations for an explanatory wait notice.
pub fn wait_adjustments(policy:&Value,host:&Value,ledger:&[Value],asked:&[Value])->(f64,f64){
    let waiters=install_top(asked);
    let heavy=light_lane::light_lane(policy,host,&charged(ledger),&waiters).map_or_else(||host.clone(),|(_,heavy,_)|heavy);
    let adjusted=admission_host(policy,&heavy);
    (host.number("availableMegabytes")-heavy.number("availableMegabytes"),heavy.number("availableMegabytes")-adjusted.number("availableMegabytes"))
}

/// 🧮️ Applies the complete deterministic admission policy to a host sample and roster.''')])

rs_notice = base / "🎫️gate/🚪️selection/notice.rs"
edit(rs_notice, [
    ('decisions[..position].iter().map(|row| number(row, "reservedMegabytes")).sum()', 'decisions[..position].iter().filter(|row| row["reason"] != "light-lane").map(|row| number(row, "reservedMegabytes")).sum()'),
    ('    taken: f64,\n    budget: Option<f64>,', '    taken: f64,\n    lane: f64,\n    pressure: f64,\n    budget: Option<f64>,'),
    ('    let held = number(full, "unrealizedMegabytes");', '    let held = number(full, "unrealizedMegabytes");\n    let (lane, pressure) = decision::wait_adjustments(policy,host,&roster.grants,&roster.waiters);'),
    ('        need, spare, available, floor, held, taken,\n        budget: (full["binding"] == "budget").then(|| available - floor - held - number(full, "headroomMegabytes")),', '        need, spare, available, floor, held, taken, lane, pressure,\n        budget: (full["binding"] == "budget").then(|| available - lane - pressure - floor - held - number(full, "headroomMegabytes")),'),
    ('        let budget = self.budget.map_or_else(String::new, |megabytes| fill(&text(language, "waitingBudget"), &[("megabytes", number(megabytes))]));', '        let budget = (if self.lane > 0. { fill(&text(language, "waitingLane"), &[("megabytes", number(self.lane))]) } else { String::new() }) + &(if self.pressure > 0. { fill(&text(language, "waitingPressure"), &[("megabytes", number(self.pressure))]) } else { String::new() }) + &self.budget.map_or_else(String::new, |megabytes| fill(&text(language, "waitingBudget"), &[("megabytes", number(megabytes))]));'),
])

patch = []
for path, (old, new) in changes.items():
    patch.extend(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True), fromfile="a/"+path, tofile="b/"+path))
(ticket / "capacity-wait-diagnostics.patch").write_text("".join(patch))
print(f"staged {len(changes)} files")
