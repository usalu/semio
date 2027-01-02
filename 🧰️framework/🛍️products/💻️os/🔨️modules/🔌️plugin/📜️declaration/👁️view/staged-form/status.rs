//! 🚦️ Bounded nonvisual source metadata borrows the neutral status owner without serializing a model.
use super::{StagedPayloadKind as Kind,StagedPayloadNode as Node,StagedPayloadSource};
use semio_framework::action_staging::{staged_commit_number_tag, StagedFormStatus, StagedFormTextFormat, STAGED_COMMIT_LIST};
use semio_framework_value::{DslValue,ValueError,ValueRefusalKind};
pub struct StagedStatusPayload<'a>{pub status:&'a StagedFormStatus}
fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvalidValue,"staging.status")}
fn node<'a>(key:Option<&'a str>,value:Kind<'a>)->Node<'a>{Node{key,value}}
impl StagedPayloadSource for StagedStatusPayload<'_>{
    fn identity(&self)->usize{self.status as*const _ as usize}
    fn node(&self,path:&[usize])->Result<Node<'_>,ValueError>{
        let status=self.status;
        match path{
            []=>{if !status.admitted()||status.diagnostics.len()>16||!StagedFormTextFormat::DecimalU64.admits(&status.diagnostic_offset)||!StagedFormTextFormat::DecimalU64.admits(&status.diagnostic_total){return Err(invalid());}Ok(node(None,Kind::Map(6)))},
            [0]=>Ok(node(Some("token"),Kind::Map(4))),
            [0,index]=>{let(key,value)=match index{0=>("action",status.token.action.as_str()),1=>("generation",status.token.generation.as_str()),2=>("revision",status.token.revision.as_str()),3=>("window",status.token.window.as_str()),_=>return Err(invalid())};Ok(node(Some(key),Kind::Text(value)))},
            [1]=>Ok(node(Some("ready"),Kind::Bool(status.ready))),
            [2]=>Ok(node(Some("diagnostics"),Kind::List(status.diagnostics.len()))),
            [2,index] if *index<status.diagnostics.len()=>Ok(node(None,Kind::Map(3))),
            [2,index,field]=>{let value=status.diagnostics.get(*index).ok_or_else(invalid)?;match field{0=>{if value.path.len()>64{return Err(invalid());}Ok(node(Some("path"),Kind::List(value.path.len())))},1=>Ok(node(Some("code"),Kind::Text(&value.code))),2=>Ok(node(Some("label"),Kind::Map(2))),_=>Err(invalid())}},
            [2,index,0,item]=>Ok(node(None,Kind::Text(status.diagnostics.get(*index).and_then(|value|value.path.get(*item)).ok_or_else(invalid)?))),
            [2,index,2,locale]=>{let label=&status.diagnostics.get(*index).ok_or_else(invalid)?.label;let(key,value)=match locale{0=>("en",label.en.as_str()),1=>("de",label.de.as_str()),_=>return Err(invalid())};Ok(node(Some(key),Kind::Text(value)))},
            [3]=>Ok(node(Some("diagnosticOffset"),Kind::Text(&status.diagnostic_offset))),
            [4]=>Ok(node(Some("diagnosticTotal"),Kind::Text(&status.diagnostic_total))),
            [5]=>Ok(node(Some("commitArgs"),match status.commit_args.as_ref(){Some(DslValue::Object(rows))=>Kind::Map(rows.len()),None=>Kind::Null,_=>return Err(invalid())})),
            [5,rest @ ..]=>commit_node(status.commit_args.as_ref().ok_or_else(invalid)?,rest),
            _=>Err(invalid()),
        }
    }
}

fn commit_node<'a>(mut value:&'a DslValue, mut path:&[usize])->Result<Node<'a>,ValueError>{
    let mut key=None;
    loop {
        match (value,path) {
            (DslValue::Object(rows),[])=>return Ok(node(key,Kind::Map(rows.len()))),
            (DslValue::Object(rows),[index,rest @ ..])=>{
                let (name,child)=rows.get(*index).ok_or_else(invalid)?;
                key=Some(name.as_str()); value=child; path=rest;
            }
            (DslValue::Array(_),[])=>return Ok(node(key,Kind::List(2))),
            (DslValue::Array(_),[0])=>return Ok(node(None,Kind::Text(STAGED_COMMIT_LIST))),
            (DslValue::Array(rows),[1])=>return Ok(node(None,Kind::List(rows.len()))),
            (DslValue::Array(rows),[1,index,rest @ ..])=>{
                key=None; value=rows.get(*index).ok_or_else(invalid)?; path=rest;
            }
            (DslValue::Number(number),path)=>{
                let tag=staged_commit_number_tag(*number).ok_or_else(invalid)?;
                return match path {
                    []=>Ok(node(key,Kind::List(2))),
                    [0]=>Ok(node(None,Kind::Text(tag))),
                    [1]=>Ok(node(None,Kind::NumberWord(*number))),
                    _=>Err(invalid()),
                };
            }
            (DslValue::Null,[])=>return Ok(node(key,Kind::Null)),
            (DslValue::Bool(value),[])=>return Ok(node(key,Kind::Bool(*value))),
            (DslValue::String(value),[])=>return Ok(node(key,Kind::Text(value))),
            _=>return Err(invalid()),
        }
    }
}

#[cfg(test)]
#[path="status-source-tests.rs"]
mod status_source_tests;
