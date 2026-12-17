"""🧪 Generate exact Draw range admission tests from the neutral JSON cases."""
import json
from pathlib import Path
import sys

ticket = Path(__file__).parent
stage = Path(".cache/drcmd")
manifest = json.loads((stage / "stage.json").read_bytes())
path = next(name for name in manifest["bases"] if name.endswith(".rs"))
assert manifest["bases"][path] is None and not Path(path).exists()
source = (stage / "tree" / path).read_text().split("\n", 1)[1]
case = json.loads((ticket / "draw-range-command-admission-cases.json").read_bytes())

def text(value):
    return json.dumps(value, ensure_ascii=False)

def dsl(value):
    if isinstance(value, bool):
        return "DslValue::Bool(" + str(value).lower() + ")"
    if isinstance(value, int):
        return f"DslValue::Number(Number::UInt({value}))"
    if isinstance(value, str):
        return f"DslValue::String({text(value)}.into())"
    if isinstance(value, dict):
        return "DslValue::Object(vec![" + ",".join(f"({text(key)}.into(),{dsl(item)})" for key,item in sorted(value.items())) + "])"
    if isinstance(value, list):
        return "DslValue::Array(vec![" + ",".join(map(dsl,value)) + "])"
    raise TypeError(value)

prefix = r'''
extern crate self as semio_framework_value;
extern crate self as semio_os_kernel;
pub enum Number{UInt(u64),Int(i64),Float(f64)}
pub enum DslValue{Number(Number),String(String),Bool(bool),Object(Vec<(String,DslValue)>),Array(Vec<DslValue>)}
#[derive(PartialEq,Eq)]
pub struct LocalInteractionIdentity{app_instance_id:u32,generation:u64,revision:[u8;32],document_revision:[u8;32],topology_revision:[u8;32]}
'''
suite = r'''
mod tests {
    use super::*;
    fn authority()->LocalInteractionIdentity {
        LocalInteractionIdentity{ app_instance_id:0,generation:u64::MAX,revision:[0xaa;32],document_revision:[0xcc;32],topology_revision:[0xdd;32] }
    }
    fn authorized(action:&str,value:&DslValue)->bool {
        let Ok(parsed)=decode_draw_range(action,value) else {return false;};
        let result=if action==LAYERS_RANGE_RETIRE{admit_retirement(&parsed,"7",&authority())}else{admit_current(&parsed,"7",&authority())};
        if result.is_err(){return false;}
        if let DrawRangeRequest::Prepare{expansion,..}=parsed.request {
            return (0..expansion.len()).all(|i| expansion.row(i).is_ok_and(|v|v.is_some()));
        }
        true
    }
    #[test]
    fn original_expansion_is_checked_in_place_and_rejects_repeated_keys() {
        let data=vec![("drawing-play-layers".to_string(),DslValue::Bool(true)),("drawing-play-layers".to_string(),DslValue::Bool(false))];
        let rows=ExpansionRows{entries:&data};
        let actual=rows.row(0).unwrap().unwrap().0;
        assert_eq!(actual.as_ptr(),data[0].0.as_ptr());
        assert_eq!(rows.row(1),Err(DrawRangeCommandError::Record));
        assert_eq!(rows.row(2),Ok(None));
        assert!(rows.row_work(0).unwrap()>0);
        assert!(rows.row_work(2).is_none());
    }
    #[test]
    fn whole_js_floats_are_checked_without_rounding() {
        assert_eq!(counter(&DslValue::Number(Number::Float(1.0))),Ok(1));
        assert_eq!(counter(&DslValue::Number(Number::Float(1.5))),Err(DrawRangeCommandError::Value));
        assert_eq!(counter(&DslValue::Number(Number::Float(f64::INFINITY))),Err(DrawRangeCommandError::Value));
        assert_eq!(counter(&DslValue::Number(Number::Float(9_007_199_254_740_992.0))),Err(DrawRangeCommandError::Value));
    }
'''
for row in case["cases"]:
    name = row["name"].replace("-", "_")
    allowed = str(row["allowed"]).lower()
    suite += f"\n    #[test]\n    fn {name}(){{assert_eq!(authorized({text(row['action'])},&{dsl(row['arguments'])}),{allowed});}}\n"
larger = case["cases"][0]["arguments"]
larger["request"]["expansion"] = {f"drawing-play-layers␟nested-{i:03d}": i%2==0 for i in range(case["completeDisclosure"])}
suite += f'''
    #[test]
    fn discloses_all_rows_beyond_the_old_view_boundary() {{
        let input={dsl(larger)};
        let c=decode_draw_range(LAYERS_RANGE_PREPARE,&input).unwrap();
        let DrawRangeRequest::Prepare{{expansion,..}}=c.request else {{panic!("prepare")}};
        assert_eq!(expansion.len(),{case["completeDisclosure"]});
        assert_eq!(expansion.row(139),Ok(Some(("drawing-play-layers␟nested-139",false))));
    }}
}}
'''
out = Path(sys.argv[1])
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(prefix+"\nmod implementation {\n"+source+suite+"\n}")
print(out)
