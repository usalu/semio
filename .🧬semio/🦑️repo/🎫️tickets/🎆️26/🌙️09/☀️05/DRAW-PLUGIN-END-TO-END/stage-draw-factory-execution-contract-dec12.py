"""🎯 Keep retained factory registration aligned with its ActionBus execution contract."""

import hashlib
import json
import sys
import zipfile
from pathlib import Path


def sha(body):
    return hashlib.sha256(body).hexdigest()


def replace(original, old, updated):
    assert original.count(old) == 1, old[:100]
    return original.replace(old, updated)


root = Path(sys.argv[1]) / "🗑️generated"
source_bases = {}
with zipfile.ZipFile(root / "draw-factory-contract-current-dec12.zip") as capture:
    observed = json.loads(capture.read("manifest.json"))
    heads = observed["entries"].copy()
    for change in sorted(observed["matches"], key=lambda row: row["hlc"]):
        heads[change["path"]] = change
    for name in observed["live"]:
        row = heads[name]
        assert row["operation"] == "put"
        base = capture.read("peer/" + row["sha256"])
        assert sha(base) == row["sha256"]
        source_bases[name] = (base.decode(), row["sha256"])

bus_path = next(name for name in source_bases if name.endswith("🎯️action-bus/🦀️.rs"))
registry_path = next(name for name in source_bases if name.endswith("🧾️bounded-proof-and-factory-registry/🦀️.rs"))
bus, bus_base = source_bases[bus_path]
assert bus_base == "994d99e9caf31512b931d38962f45a23dbf10dc76b0530838ba0a25d4d04783b"
registry_base = source_bases[registry_path][1]
with zipfile.ZipFile(root / "draw-mounted-editor-metadata-overlay-dec12.zip") as overlay:
    registry = overlay.read("tree/" + registry_path).decode()
    staged = json.loads(overlay.read("manifest.json"))
    assert sha(registry.encode()) == staged["files"][registry_path]["sha256"]
assert registry_base == "faf65e480b15a99327825af42fc5cb4a4a838e12d6921dcbfc4775334f7ce084"
registry = replace(registry,
"""        let mut factory_contracts = keys.iter().map(|key| (key.tool_id.clone(), factory.execution_contract_of(key))).collect::<BTreeMap<_, _>>();
        self.bus.register_once(factory).map_err(|error| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.owner-registration"), error.to_string()))?;
        for key in keys {
            if self.registrations.contains_key(&key.tool_id) {
                return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.owner-duplicate"), format!("duplicate app-owned tool {}", key.tool_id)));
            }
            let contract = factory_contracts.remove(&key.tool_id).expect("contract of every validated key");
""",
"""        if let Some(key) = keys.iter().find(|key| self.registrations.contains_key(&key.tool_id)) {
            return Err(Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.owner-duplicate"), format!("duplicate app-owned tool {}", key.tool_id)));
        }
        let contract = factory.execution_contract();
        self.bus.register_once(factory).map_err(|error| Fault::new(FaultOrigin::Framework, FaultCode::new("interactive-job.owner-registration"), error.to_string()))?;
        for key in keys {
""")
bus = replace(bus,
"""                if (*registered_type_id, *registered_type_name, registered_schema.as_str()) != identity {
                    return Err(ToolRegistrationError::DuplicateKey { key: key.clone() });
                }
""",
"""                if (*registered_type_id, *registered_type_name, registered_schema.as_str()) != identity {
                    return Err(ToolRegistrationError::DuplicateKey { key: key.clone() });
                }
                if inner.contract_by_key.get(key) != Some(&contract) {
                    return Err(ToolRegistrationError::InvalidExecutionContract {
                        key: key.clone(),
                        detail: "execution contract differs from the registered factory",
                    });
                }
""")
manifest = {"version":1,"id":"draw-factory-execution-contract-dec12","lane":"agent",
            "title":"Align Draw Factory and Action Bus Execution Contracts",
            "bases":{bus_path:bus_base,registry_path:registry_base},"deletes":[]}
dest = root / "draw-factory-execution-contract-dec12.zip"
with zipfile.ZipFile(dest,"x",zipfile.ZIP_DEFLATED) as stage:
    for name, body in {"stage.json":json.dumps(manifest,ensure_ascii=False), "tree/"+bus_path:bus, "tree/"+registry_path:registry}.items():
        stage.writestr(zipfile.ZipInfo(name),body.encode(),compress_type=zipfile.ZIP_DEFLATED)
print(json.dumps({"events":observed["eventCount"],"sha256":sha(dest.read_bytes())}))
