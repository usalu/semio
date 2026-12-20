use super::{WARDEN, integer, shape, snapshot, text, warden_directory, whole};
use serde_json::{Value,json};
use std::{cmp::Reverse,collections::BTreeSet,path::Path};

/// 📸 Reads the Warden's retained diagnostic slots without collecting a new host sample.
pub fn warden_pressure_history(directory:&Path,now:u64,cancelled:&dyn Fn()->bool)->Option<Value>{
    if cancelled() || now==0 {return None;}
    let policy=&WARDEN["definitions"]["PressureCheckpointPolicy"]["const"];
    let buckets=whole(&policy["buckets"]).filter(|count|(1..=21).contains(count))?;
    let interval=whole(&policy["bucketMilliseconds"]).filter(|value|*value>0)?;
    let maximum=whole(&policy["maximumBytes"]).filter(|bytes|(1..=4096).contains(bytes))? as usize;
    let prefix=text(policy,"prefix");
    let root=warden_directory(directory);
    let mut checkpoints=Vec::new();
    if root.symlink_metadata().is_ok_and(|metadata|metadata.is_dir()&&!metadata.is_symlink()){
        for bucket in 0..buckets {
            for level in ["calm","guard","danger"] {
                if cancelled(){return None;}
                let path=root.join(format!("{prefix}-{bucket}-{level}.json"));
                let Some(row)=snapshot::bounded_document(&path,maximum)else{continue;};
                let Some(at)=whole(&row["atMs"]).filter(|at|*at>0&&*at<=now)else{continue;};
                if at/interval%buckets==bucket && row["level"]==level && checkpoint_shape(&row) && observation_interval(&row,at) && association_evidence(&row) && memory_evidence(&row,policy) {
                    checkpoints.push(row);
                }
            }
        }
    }
    checkpoints.sort_unstable_by_key(|row|Reverse(integer(row,"atMs")));
    (!cancelled()).then(||json!({"version":1,"observedAtMs":now,"checkpoints":checkpoints}))
}

fn checkpoint_shape(row: &Value) -> bool {
    if !shape(&WARDEN, "PressureCheckpoint", row) { return false; }
    let (Some(subjects), Some(grants), Some(version)) =
        (row["subjects"].as_array(), row["grants"].as_array(), whole(&row["version"]))
    else { return false; };
    let owns = version == 2;
    (owns || row.get("memory").is_none())
        && subjects.iter().all(|subject| subject.get("ownership").is_some() == owns)
        && grants.iter().all(|grant| {
            ["id", "parentId", "observedStart"].into_iter().all(|field| grant.get(field).is_some() == owns)
        })
}

fn observation_interval(row:&Value,at:u64)->bool{row.get("startedAtMs").is_none_or(|value|whole(value).is_some_and(|start|start>0&&start<=at))}

fn memory_evidence(row:&Value,policy:&Value)->bool{
    let Some(memory)=row.get("memory")else{return true;};
    if row["version"]!=2{return false;}
    if memory.is_null(){return true;}
    let Some(maximum)=whole(&policy["maximumCensusRows"])else{return false;};
    let mut total=0;
    for category in ["managed","unmanaged","unknown"]{
        let bucket=&memory[category];
        let (Some(processes),Some(missing),Some(overflow))=(whole(&bucket["processes"]),whole(&bucket["missingResident"]),bucket["overflow"].as_bool())else{return false;};
        let resident=&bucket["residentKilobytes"];
        if processes>maximum||missing>processes{return false;}
        if processes==0{
            if overflow||whole(resident)!=Some(0){return false;}
        }else if overflow||missing==processes{
            if (overflow&&missing==processes)||!resident.is_null(){return false;}
        }else if whole(resident).is_none(){return false;}
        total+=processes;
    }
    total>0&&total<=maximum
}

fn association_evidence(row:&Value)->bool{
    if row["version"]==1 {return true;}
    let (Some(subjects),Some(grants),Some(omitted_grants))=(row["subjects"].as_array(),row["grants"].as_array(),whole(&row["omittedGrants"]))else{return false;};
    let mut ids=BTreeSet::new();
    for grant in grants{
        if grant["observedStart"].as_str().is_some(){
            let Some(id)=grant["id"].as_str()else{return false;};
            if whole(&grant["startMs"]).is_none_or(|start|start==0)||!ids.insert(id){return false;}
        }
    }
    subjects.iter().all(|subject|{
        let ownership=&subject["ownership"];
        let (Some(links),Some(omitted))=(ownership["links"].as_array(),whole(&ownership["omitted"]))else{return false;};
        let start=subject["start"].as_str().filter(|start|!start.is_empty());
        if start.is_none()&&(!links.is_empty()||omitted>0||ownership["unverified"]!=true){return false;}
        let total=omitted_grants.saturating_add(grants.len() as u64);
        if omitted.saturating_add(links.len() as u64)>total{return false;}
        let mut previous=None;
        let mut seen=BTreeSet::new();
        links.iter().all(|link|{
            let (Some(index),Some(depth))=(whole(&link["grant"]).and_then(|index|usize::try_from(index).ok()),whole(&link["depth"]))else{return false;};
            let Some(grant)=grants.get(index)else{return false;};
            let ordered=previous.is_none_or(|last|last<(depth,index));
            previous=Some((depth,index));
            let same=subject["pid"]==grant["pid"];
            let Some(observed)=grant["observedStart"].as_str()else{return false;};
            ordered&&seen.insert(index)&&if depth==0{same&&start==Some(observed)}else{!same}
        })
    })
}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn checkpoint_versions_match_the_closed_generation_fixture(){
  let fixture:Value=serde_json::from_str(include_str!("../../🛡️warden/📸️pressure-checkpoint/🧪️tests/generations.json")).unwrap();
  for case in fixture.as_array().unwrap(){
   let mut row=json!({
    "version":case["version"],"atMs":90000,"code":"fixture","level":"danger","trigger":"available","hold":true,
    "host":{"totalMegabytes":16384,"availableMegabytes":160,"swapUsedMegabytes":null,"swapOutMegabytesPerSecond":null,"compressedMegabytes":null,"pressure":"critical","swapFreeMegabytes":null,"swapVolumeFreeMegabytes":null},
    "subjects":[],"omittedSubjects":0,"grants":[],"omittedGrants":0
   });
   if case["subject"]!="empty"{
    let mut subject=json!({"pid":25,"start":null,"kind":"cargo","scope":"process","megabytes":1,"residentMegabytes":null});
    if case["subject"]=="v2"{ subject["ownership"]=json!({"links":[],"omitted":0,"unverified":true}); }
    row["subjects"].as_array_mut().unwrap().push(subject);
   }
   if case["grant"]!="empty"{
    let mut grant=json!({"pid":25,"startMs":null,"reservedMegabytes":1});
    if case["grant"]!="plain"{
     let missing=match case["grant"].as_str(){
      Some("no-id")=>"id",
      Some("no-parent")=>"parentId",
      Some("no-start")=>"observedStart",
      _=>"",
     };
     for name in ["id","parentId","observedStart"]{
      if name!=missing{grant[name]=Value::Null;}
     }
    }
    row["grants"].as_array_mut().unwrap().push(grant);
   }
   match case["memory"].as_str(){
    Some("null")=>row["memory"]=Value::Null,
    Some("value")=>{
     let empty=json!({"processes":0,"missingResident":0,"residentKilobytes":0,"overflow":false});
     row["memory"]=json!({"managed":{"processes":1,"missingResident":0,"residentKilobytes":30,"overflow":false},"unmanaged":empty,"unknown":empty});
    }
    _=>{}
   }
   let policy=&WARDEN["definitions"]["PressureCheckpointPolicy"]["const"];
   assert_eq!(checkpoint_shape(&row)&&association_evidence(&row)&&memory_evidence(&row,policy),case["valid"]==true,"{}",case["name"]);
  }
 }
 #[test]
 fn memory_totals_require_complete_private_categories_and_consistent_counts(){
  let policy=&WARDEN["definitions"]["PressureCheckpointPolicy"]["const"];
  let empty=json!({"processes":0,"missingResident":0,"residentKilobytes":0,"overflow":false});
  let mut row=json!({"version":2,"memory":{
   "managed":{"processes":3,"missingResident":1,"residentKilobytes":42,"overflow":false},
   "unmanaged":empty,"unknown":empty
  }});
  assert!(shape(&WARDEN,"CheckpointMemory",&row["memory"]));
  assert!(memory_evidence(&row,policy));
  for (field, wrong) in [
   ("/memory/managed/missingResident",json!(4)),
   ("/memory/managed/residentKilobytes",json!(null)),
   ("/memory/managed/overflow",json!(true)),
   ("/memory/unmanaged/residentKilobytes",json!(null)),
   ("/memory/managed/processes",json!(16385))
  ]{
   let original=std::mem::replace(row.pointer_mut(field).unwrap(),wrong);
   assert!(!memory_evidence(&row,policy),"{field}");
   *row.pointer_mut(field).unwrap()=original;
  }
  row["memory"]["managed"]["command"]=json!("private");
  assert!(!shape(&WARDEN,"CheckpointMemory",&row["memory"]));
  row["memory"]=Value::Null;
  assert!(shape(&WARDEN,"CheckpointMemory",&row["memory"]));
  assert!(memory_evidence(&row,policy));
  row["version"]=json!(1);
  assert!(!memory_evidence(&row,policy));
  row.as_object_mut().unwrap().remove("memory");
  assert!(memory_evidence(&row,policy));
 }
 #[test]
 fn observation_bounds_reject_future_or_invalid_starts(){
  for (row,expected) in [(json!({}),true),(json!({"startedAtMs":99}),true),(json!({"startedAtMs":100}),true),(json!({"startedAtMs":101}),false),(json!({"startedAtMs":0}),false),(json!({"startedAtMs":null}),false)]{assert_eq!(observation_interval(&row,100),expected);}
 }
 #[test]
 fn v2_links_require_matching_process_evidence_and_retained_grants(){
  let mut row=json!({
   "version":2,"atMs":90000,"code":"fixture","level":"danger","trigger":"available","hold":true,
   "host":{"totalMegabytes":16384,"availableMegabytes":160,"swapUsedMegabytes":null,"swapOutMegabytesPerSecond":null,"compressedMegabytes":null,"pressure":"critical","swapFreeMegabytes":null,"swapVolumeFreeMegabytes":null},
   "subjects":[{"pid":25,"start":"same","kind":"cargo","scope":"tree","megabytes":50,"residentMegabytes":null,"ownership":{"links":[{"grant":0,"depth":0},{"grant":1,"depth":1}],"omitted":0,"unverified":false}}],
   "omittedSubjects":0,"grants":[
    {"pid":25,"startMs":80000,"id":"same","parentId":"ancestor","observedStart":"same","reservedMegabytes":50},
    {"pid":24,"startMs":70000,"id":"ancestor","parentId":null,"observedStart":"older","reservedMegabytes":60}
   ],"omittedGrants":0
  });
  assert!(checkpoint_shape(&row));
  assert!(association_evidence(&row));
  for (field,wrong) in [
   ("/subjects/0/ownership/links/1/grant",json!(6)),
   ("/subjects/0/ownership/links/1/depth",json!(0)),
   ("/subjects/0/ownership/links/1/grant",json!(0)),
   ("/subjects/0/ownership/omitted",json!(10)),
   ("/grants/0/observedStart",json!("reused")),
   ("/grants/0/id",json!(null)),
   ("/grants/1/id",json!("same"))
  ]{
   let original=std::mem::replace(row.pointer_mut(field).unwrap(),wrong);
   assert!(!association_evidence(&row),"{field}");
   *row.pointer_mut(field).unwrap()=original;
  }
  row["version"]=json!(1);
  assert!(!checkpoint_shape(&row));
  row["subjects"][0].as_object_mut().unwrap().remove("ownership");
  for grant in row["grants"].as_array_mut().unwrap(){
   let fields=grant.as_object_mut().unwrap();
   for property in ["id","parentId","observedStart"]{fields.remove(property);}
  }
  assert!(checkpoint_shape(&row));
  assert!(association_evidence(&row));
 }
}
