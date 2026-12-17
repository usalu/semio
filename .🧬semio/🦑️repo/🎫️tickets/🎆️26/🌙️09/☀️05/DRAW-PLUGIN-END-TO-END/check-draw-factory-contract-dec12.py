"""🎯 Execute the staged ActionBus registration against neutral factory cases."""

import json
import subprocess
import zipfile
from pathlib import Path


ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
with zipfile.ZipFile(generated / "draw-factory-execution-contract-dec12.zip") as stage:
    files = json.loads(stage.read("stage.json"))["bases"]
    bus, registry = [stage.read("tree/" + path).decode() for path in files]
assert "execution_contract_of(" not in registry
assert registry.index("self.registrations.contains_key(&key.tool_id)") < registry.index("self.bus.register_once(factory)")
assert "let contract = factory.execution_contract();" in registry
start = bus.index("pub struct ToolExecutionContract")
contracts = "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\n" + bus[start:bus.index("pub struct ErasedToolJob", start)]
first = bus.index("    pub fn register_once<")
register = bus[first:bus.index("\n    pub fn contains", first)]
cases = json.loads((ticket / "draw-factory-execution-cases-dec12.json").read_text())
known = {}
for row in cases:
    keys, bound = row["keys"], row["bound"]
    actual = len(set(keys)) == len(keys) and all(known.get(key,bound)==bound for key in keys)
    assert row["accept"] == actual
    if actual:
        known.update({key:bound for key in keys})
    assert row["state"] == known
rust = """
use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
#[derive(Clone, Debug, Ord, PartialOrd, PartialEq, Eq)]
struct ToolFactoryKey { tool_id: String }
#[derive(Debug, PartialEq, Eq)]
enum InteractiveJobClassification { Migrated }
trait ToolJobFactory: Send + 'static {
    fn keys(&self) -> &[ToolFactoryKey];
    fn classification(&self) -> InteractiveJobClassification;
    fn execution_contract(&self) -> ToolExecutionContract;
    fn payload_schema_id(&self) -> &str;
}
#[derive(Debug)]
enum ToolRegistrationError {
    EmptyFactory, NonInteractiveClassification { key:ToolFactoryKey,classification:InteractiveJobClassification },
    DuplicateKey { key:ToolFactoryKey }, InvalidExecutionContract { key:ToolFactoryKey, detail:&'static str },
}
struct OriginalWireRegistration {
    key:ToolFactoryKey, schema:String, factory_type_id:TypeId, factory_type_name:&'static str, contract:ToolExecutionContract,
}
struct ToolJobFactoryAdapter<F> { factory:F }
#[derive(Default)]
struct Registry {
    factory_by_key:BTreeMap<ToolFactoryKey,usize>,
    factory_identity_by_key:BTreeMap<ToolFactoryKey,(TypeId,&'static str,String)>,
    contract_by_key:BTreeMap<ToolFactoryKey,ToolExecutionContract>,
    original_entries:Vec<OriginalWireRegistration>,
    factories:Vec<Box<dyn Send>>,
}
#[derive(Default)]
struct ActionBus { inner:Mutex<Registry> }
struct FixtureFactory { keys:Vec<ToolFactoryKey>, bound:usize }
impl ToolJobFactory for FixtureFactory {
    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract { ToolExecutionContract::bounded_first_step(self.bound, 2, 1, 200, 200) }
    fn payload_schema_id(&self) -> &str { "draw-range-fixture" }
}
fn check(bus:&ActionBus, keys:&[&str], bound:usize, accept:bool, expected:&[(&str,usize)]) {
    let keys=keys.iter().map(|name| ToolFactoryKey{tool_id:(*name).into()}).collect();
    let result=bus.register_once(FixtureFactory { keys, bound });
    assert_eq!(result.is_ok(),accept);
    let inner=bus.inner.lock().unwrap();
    let actual=inner.contract_by_key.iter().map(|(key,value)|(key.tool_id.as_str(),value.max_raw_wire_bytes)).collect::<Vec<_>>();
    assert_eq!(actual,expected);
    assert_eq!(inner.original_entries.len(),actual.len());
    for row in &inner.original_entries {
        assert_eq!(inner.contract_by_key.get(&row.key),Some(&row.contract));
    }
}
""" + contracts + "\nimpl ActionBus {\n" + register + "\n}\nfn main(){ let bus=ActionBus::default();\n"
for row in cases:
    keys = ",".join(json.dumps(key) for key in row["keys"])
    state = ",".join(f"({json.dumps(key)},{value})" for key,value in sorted(row["state"].items()))
    rust += f'check(&bus,&[{keys}],{row["bound"]},{str(row["accept"]).lower()},&[{state}]);\n'
rust += "}\n"
out = generated / "factory-native-abi"
out.mkdir(exist_ok=True)
source = out / "main.rs"
source.write_text(rust)
witness = out / "witness"
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2021","-A","warnings","-o",str(witness),str(source)], check=True)
subprocess.run([str(witness)], check=True)
print(f"{len(cases)} neutral registration cases passed against the staged ActionBus method")
