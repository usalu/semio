from pathlib import Path
import copy
import difflib
import hashlib
import json
import sys

pins = {"✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native-singletons/📊️outputs/🦀️.rs":"73f2b269ef4cdb9c495475df4fae9311eba85166e70bb684c4f009c1f5970614","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native-singletons/📊️outputs/🔣️.json":"fd8e80b53785a146dcfc4b3a6faf4effc81d6b5c49a75d402dca8c43467efcb7","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native-singletons/📊️outputs/tests.rs":"856395fe503225b303213071cc069d6903e38ab2bfaa7c1057c8c9e4f43c0e1b","✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/✨️derive/📊️outputs/🦀️.rs":"57c1536abe54948bfedc5bd17cef58d25adff028c80567a7ac6731530e4bbbb3"}
paths = list(pins)
inputs = {}
for path, digest in pins.items():
    raw = Path(path).read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest:
        raise SystemExit(f"Changed input {path}")
    inputs[path] = raw.decode("utf8")

def replace_exact(source, changes):
    for before, after in changes:
        expected = 2 if before == 'P::frequency(p.get()).ok_or_else(invalid)?' else 1
        if source.count(before) != expected:
            raise SystemExit(f"Expected {expected} change(s) for {before!r}")
        source = source.replace(before, after)
    return source

owner = replace_exact(inputs[paths[0]], [["actual composite string identity","actual name, key and cadence identity"],["genuine two-string identity","genuine name, key and cadence identity"],["fn frequency(p:&Self::Payload)->Option<OutputReportFrequency>;","fn frequency(p:&Self::Payload)->OutputReportFrequency;"],[" fn scan_bytes(&self,p:"," fn cadence_scan_demand()->RetirementDemand { scalar(2*size_of::<OutputReportFrequency>()+2*size_of::<Option<OutputReportFrequency>>()+3*size_of::<usize>()+2) }\n fn scan_bytes(&self,p:"],["   4=>Ok((scalar(2*self.scan_bytes(p,o)?+4*size_of::<usize>()+3),1)),","   4=>Ok((scalar(2*self.scan_bytes(p,o)?+4*size_of::<usize>()+3),1)),\n   5=>Ok((Self::cadence_scan_demand(),1)),"],["P::frequency(p.get()).ok_or_else(invalid)?","P::frequency(p.get())"],["if self.field==0{self.field=1}else if P::INSERT{self.outcome=Some(RowOutcome::Duplicate);self.phase=99}else{self.rank=self.position;u32::try_from(self.rank).map_err(|_|invalid())?;self.inverse_freq=Some(*row.reporting_frequency.get());self.inverse_field=0;self.phase=20}","if self.field==0{self.field=1}else{self.phase=5}"],["    20=>{self.inverse_stage","    5=>{\n      let row=P::rows(o).get().get(self.position).ok_or_else(invalid)?;\n      let frequency=*row.reporting_frequency.get();\n      if frequency!=P::frequency(p.get()) {\n       self.position+=1;\n       self.phase=3;\n      } else if P::INSERT {\n       self.outcome=Some(RowOutcome::Duplicate);\n       self.phase=99;\n      } else {\n       self.rank=self.position;\n       u32::try_from(self.rank).map_err(|_|invalid())?;\n       self.inverse_freq=Some(frequency);\n       self.inverse_field=0;\n       self.phase=20;\n      }\n      progress=receipt(Self::cadence_scan_demand());\n     },\n    20=>{self.inverse_stage"]])
derive = replace_exact(inputs[paths[3]], [["[\"name\",\"key\"]){return Err(error(\"reporting identity is exactly its authored name and key\"))}","[\"name\",\"key\",\"reporting_frequency\"]){return Err(error(\"reporting identity requires the exact authored name, key and cadence\"))}"],["else{vec![\"name\",\"key\"]};if fields.named","else{vec![\"name\",\"key\",\"reporting_frequency\"]};if fields.named"],["let frequency=if insert{quote!(Some(p.reporting_frequency))}else{quote!({let _=p;None})};"," "],["crate::RemoveOutputVariable{name:v.name,key:v.key}.into()","crate::RemoveOutputVariable{name:v.name,key:v.key,reporting_frequency:v.reporting_frequency}.into()"],["fn frequency(p:&#name)->Option<crate::model::OutputReportFrequency>{#frequency}","fn frequency(p:&#name)->crate::model::OutputReportFrequency{p.reporting_frequency}"],[" let name=&input.ident;let plan="," if !schema[\"required\"].as_array().is_some_and(|fields|fields.iter().any(|field|field==\"reportingFrequency\")){return Err(error(\"reporting cadence must be present in the authored wire identity\"))}\n let name=&input.ident;let plan="]])
native_law = replace_exact(inputs[paths[2]], [
    ('"key":case["payload"]["key"]})}else', '"key":case["payload"]["key"],"reportingFrequency":case["payload"]["reportingFrequency"]})}else'),
])

law = json.loads(inputs[paths[1]])
assert law["identity"] == ["name", "key"]
law["identity"].append("reporting_frequency")
cases = {row["id"]: row for row in law["cases"]}
pair = cases["duplicate-frequency"]
daily = copy.deepcopy(pair["before"][0])
hourly = {**daily, "reporting_frequency": "Hourly"}
pair.update(outcome="changed", after=[daily, hourly])
pair["id"] = "insert-distinct-cadence"
law["cases"].append({
    "id": "duplicate-exact-cadence", "insert": True, "before": [daily, hourly],
    "payload": copy.deepcopy(pair["payload"]), "outcome": "duplicate",
})
for label in ("remove", "missing"):
    cases[label]["payload"]["reportingFrequency"] = "Daily"
law["cases"].extend([
    {
        "id": "remove-second-cadence", "insert": False, "before": [hourly, daily],
        "payload": {"name": daily["name"], "key": daily["key"], "reportingFrequency": "Daily"},
        "outcome": "changed", "after": [hourly],
        "inverse": {"name": daily["name"], "key": daily["key"], "reportingFrequency": "Daily", "index": 1},
    },
    {
        "id": "missing-distinct-cadence", "insert": False, "before": [hourly],
        "payload": {"name": daily["name"], "key": daily["key"], "reportingFrequency": "Daily"},
        "outcome": "missing",
    },
])
law["cancelCuts"] = sorted(set(law["cancelCuts"]) | {6, 7})
staged = dict(zip(paths, [owner, json.dumps(law, indent=2, ensure_ascii=False) + "\n", native_law, derive], strict=True))

if len(sys.argv) > 1:
    if sys.argv[1] == "--oracle":
        json.dump({"identity": law["identity"], "cases": law["cases"]}, sys.stdout, ensure_ascii=False)
    elif sys.argv[1] == "--rust":
        json.dump({path: updated for path, updated in staged.items() if path.endswith(".rs")}, sys.stdout, ensure_ascii=False)
    else:
        raise SystemExit("Expected --oracle or --rust")
    raise SystemExit(0)

patch = ""
for path, updated in staged.items():
    assert inputs[path] != updated
    patch += "".join(difflib.unified_diff(inputs[path].splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path))
out = Path(__file__).parent / "🗑️generated" / "out-cadence"
out.mkdir(parents=True, exist_ok=True)
(out / "retained.patch").write_text(patch, encoding="utf8")
(out / "retained-pins.json").write_text(json.dumps({path: {"before": pins[path], "after": hashlib.sha256(data.encode("utf8")).hexdigest()} for path, data in staged.items()}, indent=2, ensure_ascii=False) + "\n", encoding="utf8")
print(f"{len(staged)} exact staged paths; patch {hashlib.sha256(patch.encode('utf8')).hexdigest()}")
