from pathlib import Path
from hashlib import sha256
import json
ticket=Path(__file__).parent
stage=ticket/"🗑️generated"/"top-mark-stage"
stage.mkdir(parents=True,exist_ok=True)
root=Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate")
status=root/"📖️status/🦀️.rs"
selection=root/"🚪️selection/🦀️.rs"
manifest=root/"🚪️selection/📦️packages/🦀️rust/Cargo.toml"
targets=[status,selection,manifest]
original={p:p.read_text() for p in targets}
def replace(source, old, new):
 assert source.count(old)==1, repr(old)
 return source.replace(old,new)
helper='''//! 🏷️ Applies the same bounded priority marks to status and admission.
use semio_framework_process_lease_status::snapshot;
use serde_json::{json,Value};
use std::{collections::HashSet,path::Path};

pub fn apply(directory:&Path,waiters:&mut [Value],now:u64){
    let protocol=&semio_framework_capacity_sampling::SCHEMA["definitions"]["Protocol"]["const"];
    let integer=|key:&str|protocol[key].as_u64().unwrap_or_default();
    let marks=snapshot::document(&directory.join(protocol["topMarksFile"].as_str().unwrap_or_default())).unwrap_or(Value::Null);
    let marks:HashSet<_>=marks["marks"].as_array().into_iter().flatten().rev().filter_map(|row|{
        let target=row["target"].as_str()?;
        (now as f64-row["atMs"].as_f64()?<integer("topMarkTtlMilliseconds") as f64).then_some(target)
    }).take(integer("maximumTopMarks") as usize).collect();
    for row in waiters {
        let request=&row["request"];
        if request["priority"]!="lent"&&[&request["id"],&row["session"],&request["label"],&request["inherit"]].iter()
            .any(|value|value.as_str().is_some_and(|label|marks.contains(label))){row["request"]["priority"]=json!("top");}
    }
}
'''
helper+="""
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marked_older_waiter_and_lent_exclusion() {
        let root=std::env::var_os("SEMIO_TOP_MARK_TEST_ROOT").expect("ticket-owned test root");
        let root=Path::new(&root);
        std::fs::create_dir_all(root).unwrap();
        let protocol=&semio_framework_capacity_sampling::SCHEMA["definitions"]["Protocol"]["const"];
        let file=root.join(protocol["topMarksFile"].as_str().unwrap());
        std::fs::write(&file,serde_json::to_vec(&json!({"marks":[{"target":"worksheet","atMs":1000}]})).unwrap()).unwrap();
        let mut rows=vec![
            json!({"arrivedAtMs":1,"request":{"id":"worksheet","priority":"batch"}}),
            json!({"arrivedAtMs":2,"request":{"id":"installer","priority":"interactive","install":true}}),
            json!({"request":{"id":"worksheet","priority":"lent"}})
        ];
        apply(root,&mut rows,1000);
        assert_eq!(rows[0]["request"]["priority"],"top");
        assert_eq!(rows[1]["request"]["priority"],"interactive");
        assert_eq!(rows[2]["request"]["priority"],"lent");
        let promoted=semio_framework_capacity_decision::install_top(&rows);
        assert_eq!(promoted[0]["request"]["priority"],"top");
        assert_eq!(promoted[1]["request"]["priority"],"top");
        assert!(promoted[0]["arrivedAtMs"].as_u64().unwrap()<promoted[1]["arrivedAtMs"].as_u64().unwrap());
        let expiry=1000+protocol["topMarkTtlMilliseconds"].as_u64().unwrap();
        rows[0]["request"]["priority"]=json!("batch");
        apply(root,&mut rows,expiry);
        assert_eq!(rows[0]["request"]["priority"],"batch");
        std::fs::remove_file(file).unwrap();
    }
}
"""
s=original[status]
s=replace(s,'collections::{HashMap,HashSet}','collections::HashMap')
s=replace(s,'use semio_framework_capacity_decision as decision;','#[path = "../top_marks.rs"]\nmod top_marks;\n\nuse semio_framework_capacity_decision as decision;')
a=s.index('    let marks=snapshot::document(&directory.join(text(protocol(),"topMarksFile")))')
b=s.index('    let mut waiters=Vec::new();',a)
s=s[:a]+s[b:]
old='''            let request=&row["request"];
            if request["priority"]!="lent"&&[&request["id"],&row["session"],&request["label"],&request["inherit"]].iter()
                .any(|value|value.as_str().is_some_and(|label|marks.contains(label))){row["request"]["priority"]=json!("top");}
            waiters.push(row);'''
s=replace(s,old,'            waiters.push(row);')
s=replace(s,'    Some(waiters)\n}', '    top_marks::apply(directory,&mut waiters,now);\n    Some(waiters)\n}')
s=replace(s,'if let Some(mut row)=snapshot::document(&path).filter(|row|shape(&SCHEMA,"Waiter",row)){','if let Some(row)=snapshot::document(&path).filter(|row|shape(&SCHEMA,"Waiter",row)){')
a=original[selection]
a=replace(a,'#[path = "policy.rs"]','#[path = "../top_marks.rs"]\nmod top_marks;\n\n#[path = "policy.rs"]')
a=replace(a,'        let (jobs, memory, reason) = match policy::pick','        top_marks::apply(self.root, &mut roster.waiters, at);\n        let (jobs, memory, reason) = match policy::pick')
m=original[manifest]
m=replace(m,'semio-framework-process-identity =', 'semio-framework-process-lease-status = { path = "../../../../../../🔒️leases/📋️status/📦️packages/🦀️rust" }\nsemio-framework-process-identity =')
candidates={status:s,selection:a,manifest:m,root/"top_marks.rs":helper}
names=["status.rs","selection.rs","Cargo.toml","top_marks.rs"]
for (p,body),name in zip(candidates.items(),names): (stage/name).write_text(body)
(stage/"stage.json").write_text(json.dumps({"bases":{str(p):sha256(p.read_bytes()).hexdigest() for p in targets},"absent":[str(root/"top_marks.rs")],"candidates":{str(p):sha256(body.encode()).hexdigest() for p,body in candidates.items()}},indent=2)+"\n")
print(stage)
