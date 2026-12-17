use crate::record_schema;
use serde_json::Value;
use std::sync::LazyLock;

static SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!(
    "../../📚️library/🏗️build/🧾️ci-report/🧬️schema/🔣️.json"
)).expect("authored build report schema"));

#[derive(Debug,PartialEq)]
pub(super) enum Error {
    Incomplete,
    Invalid,
    TooLarge(usize),
    Cancelled,
}

pub(super) fn decode(bytes:&[u8],complete:bool,limit:usize,cancelled:impl Fn()->bool)->Result<(Value,usize),Error> {
    if cancelled(){return Err(Error::Cancelled);}
    if !complete{return Err(Error::Incomplete);}
    let report:Value=serde_json::from_slice(bytes).map_err(|_|Error::Invalid)?;
    if !record_schema::validates(&report,&SCHEMA["definitions"]["DryRunPlan"],&SCHEMA){
        return Err(Error::Invalid);
    }
    let tasks=report["tasks"]["tasks"].as_object().ok_or(Error::Invalid)?;
    for (key,task) in tasks {
        if cancelled(){return Err(Error::Cancelled);}
        if task["id"].as_str()!=Some(key){return Err(Error::Invalid);}
    }
    let size=super::result_preview::compact_bytes(&report);
    if cancelled(){return Err(Error::Cancelled);}
    if size>limit{return Err(Error::TooLarge(size));}
    Ok((report,size))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn inline_plan_results_follow_the_neutral_vectors() {
        let fixture:Value=serde_json::from_str(include_str!("task-plan.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap(){
            let mut plan=fixture["base"].clone();
            let bytes=match case["form"].as_str().unwrap(){
                "base"=>plan.to_string(),
                "wrongShape"=>json!({"tasks":"not a graph","pad":"unused".repeat(12)}).to_string(),
                "wrongDependency"=>{
                    plan["tasks"]["dependencies"]["fixture:build"]=json!([42]);
                    plan.to_string()
                }
                "wrongIdentity"=>{
                    plan["tasks"]["tasks"]["fixture:build"]["id"]=json!("foreign:build");
                    plan.to_string()
                }
                "partial"=>"{\"tasks\":".into(),
                kind=>panic!("unknown fixture kind {kind}"),
            };
            let outcome=decode(bytes.as_bytes(),case["complete"].as_bool().unwrap(),case["limit"].as_u64().unwrap() as usize,||case["cancelled"]==true);
            let state=match outcome {
                Ok((report,size))=>{assert_eq!(report,plan);assert_eq!(size,bytes.len());"valid"}
                Err(Error::Incomplete)=>"incomplete",
                Err(Error::Invalid)=>"invalid",
                Err(Error::TooLarge(size))=>{assert_eq!(size,bytes.len());"tooLarge"}
                Err(Error::Cancelled)=>"cancelled",
            };
            assert_eq!(state,case["state"].as_str().unwrap(),"{}",case["name"]);
        }
    }
}
