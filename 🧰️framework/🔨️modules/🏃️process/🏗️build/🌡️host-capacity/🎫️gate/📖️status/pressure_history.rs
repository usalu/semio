use super::{WARDEN, integer, shape, snapshot, text, warden_directory, whole};
use serde_json::{Value,json};
use std::{cmp::Reverse,path::Path};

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
                if at/interval%buckets==bucket && row["level"]==level && shape(&WARDEN,"PressureCheckpoint",&row) && observation_interval(&row,at) {
                    checkpoints.push(row);
                }
            }
        }
    }
    checkpoints.sort_unstable_by_key(|row|Reverse(integer(row,"atMs")));
    (!cancelled()).then(||json!({"version":1,"observedAtMs":now,"checkpoints":checkpoints}))
}

fn observation_interval(row:&Value,at:u64)->bool{row.get("startedAtMs").is_none_or(|value|whole(value).is_some_and(|start|start>0&&start<=at))}

#[cfg(test)]
mod tests{
 use super::*;
 #[test]
 fn observation_bounds_reject_future_or_invalid_starts(){
  for (row,expected) in [(json!({}),true),(json!({"startedAtMs":99}),true),(json!({"startedAtMs":100}),true),(json!({"startedAtMs":101}),false),(json!({"startedAtMs":0}),false),(json!({"startedAtMs":null}),false)]{assert_eq!(observation_interval(&row,100),expected);}
 }
}
