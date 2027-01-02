from pathlib import Path
import hashlib, json, sys
root=Path.cwd()
base=root/"🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims"
source,schema=base/"🦀️.rs",base/"🧬️schema/🔣️.json"
pins={source:"535b455da97943adc674774f082c3c0ea410cef8ef74a3d053ec3e3d68d0a985",schema:"43bb51e4baa8d669d8d498f89071b8e85ee57a6069f59af64e6867ab28054474"}
old={p:p.read_bytes() for p in pins}
for p,value in old.items(): assert hashlib.sha256(value).hexdigest()==pins[p], f"preimage changed: {p}"
s=old[schema].decode()
before='        "maximumEventBytes": 4096,'
assert s.count(before)==1
s=s.replace(before,before+'\n        "maximumEventTimestamp": 9007199254740991,')
before='"atMs": { "type": "integer", "minimum": 0 },'
assert s.count(before)==1
s=s.replace(before,'"atMs": { "type": "integer", "minimum": 0, "maximum": 9007199254740991 },')
doc=json.loads(s)
assert doc["definitions"]["Policy"]["const"]["maximumEventTimestamp"]==doc["definitions"]["Event"]["properties"]["atMs"]["maximum"]
r=old[source].decode()
before='        if value["version"].as_f64() != Some(1.0) || id.len() != 8'
assert r.count(before)==1
r=r.replace(before,'        if at > limit("maximumEventTimestamp") || value["version"].as_f64() != Some(1.0) || id.len() != 8')
before='    let nonce = RandomState::new().hash_one((at, std::process::id(), agent, path));'
assert r.count(before)==1
r=r.replace(before,'    if at > limit("maximumEventTimestamp") || !valid_name(agent, 40) { return Err(io::Error::from(io::ErrorKind::InvalidInput)); }\n'+before)
before="        let mut replay = self.offline;"
assert r.count(before)==1
r=r.replace(before,before+"\n        let mut origins_unlisted = false;")
before="                fs::read_dir(&origins).map(|entries| (origins, entries.filter_map(Result::ok).map(|entry| entry.file_name()).collect::<Vec<_>>()))"
after="                fs::read_dir(&origins).and_then(|entries| entries.map(|entry| entry.map(|entry| entry.file_name())).collect::<io::Result<Vec<_>>>().map(|names| (origins, names)))"
assert r.count(before)==1
r=r.replace(before,after)
before="                _ => replay = true,"
assert r.count(before)==1
r=r.replace(before,"                _ => { replay = true; origins_unlisted = true; },")
before="        model::observe(self.model.as_deref(), listed, replay, self.offline, query)"
after="        let (events, mut status) = model::observe(self.model.as_deref(), listed, replay, self.offline, query)?;\n        if origins_unlisted { status.unlisted += 1; }\n        Ok((events, status))"
assert r.count(before)==1
r=r.replace(before,after)
updates={source:r.encode(),schema:s.encode()}
for p,value in updates.items():print(hashlib.sha256(value).hexdigest(),len(value),p.relative_to(root))
if "--apply" in sys.argv:
 for p in old:assert p.read_bytes()==old[p], f"concurrent change: {p}"
 for p,value in updates.items():p.write_bytes(value)
