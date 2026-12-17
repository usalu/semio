//! 📓️ Runs one admitted TeX document and produces its normalized auxiliary receipt.

use super::{digest,first_product,hash_product,limits,ErrorKind,Evaluation,Scratch,Sources,Workspace,ACTION_UNSUPPORTED,CANCELLED};
pub use semio_framework_repo_library_build_unit_planner::tex_policy::{environment,SCHEMA};
use semio_framework_repo_library_build_unit_planner::tex_policy::{arguments as words,rules,CONTRACT};
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

static COMPILER_VERSION:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||
    OwnedJsonSchemaValidator::compile(&CONTRACT["definitions"]["CompilerVersion"].to_string()).expect("TeX compiler identity"));
static PRINT_RECEIPT:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||{
    let schema:Value=serde_json::from_str(include_str!("../../../../../../../📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/🧬️schema/🔣️.json")).expect("Print toolchain schema");
    OwnedJsonSchemaValidator::compile(&schema["$defs"]["TectonicReceipt"].to_string()).expect("Print toolchain receipt")
});

/// 🧾️ Reads the executable's bound digest from the published Print provider receipt.
pub fn print_executable_digest<'a>(receipt:&'a Value,version:&str,target:&str,archive:&str)->Option<&'a str>{
    if PRINT_RECEIPT.validate_json(&receipt.to_string()).is_err()||receipt["version"]!=version
        ||receipt["target"]!=target||receipt["archiveSha256"]!=archive{return None;}
    receipt["binarySha256"].as_str()
}

pub type Runner<'a>=dyn Fn(&Path,&[String],&str)->Result<(bool,String),i32>+Sync+'a;

fn path(name:&str)->Result<&str,i32>{
    if name.len()>rules()["maximumPathBytes"].as_u64().unwrap() as usize || name.starts_with('-') || name.contains(['\\',':','\0'])
        || name.split('/').any(|part| matches!(part,""|"."|"..")) {return Err(ACTION_UNSUPPORTED);}
    Ok(name)
}

fn document(unit:&Value)->Option<(&str,&str)>{
    let rows=unit["sources"].as_array()?;
    if rows.len()!=1{return None;}
    let name=path(rows[0].as_str()?).ok()?;
    let stem=Path::new(name).file_stem()?.to_str()?;
    let unit_name=name.strip_suffix(".tex")?;
    if !unit["id"].as_str()?.strip_prefix("tex:").is_some_and(|id|id==unit_name){return None;}
    Some((name,stem))
}

pub(super) fn recognized(unit:&Value)->bool{
    if unit["language"]!="tex"{return false;}
    let Some((document,stem))=document(unit)else{return false;};
    let action=&unit["action"];
    let mut env=std::collections::BTreeMap::from(environment());
    env.insert("SEMIO_TEX_STEM",stem);
    let mut argv=words(document,"{out}");
    argv.insert(0,rules()["toolAlias"].as_str().unwrap().into());
    unit["kind"]=="document"&&unit["interface"]["kind"]==rules()["interface"]&&unit["outputs"]==serde_json::json!([format!("{stem}.pdf")])
        && unit["toolchain"]["parts"]==serde_json::json!([])&&COMPILER_VERSION.validate_json(&unit["toolchain"]["id"].to_string()).is_ok()
        && action["argv"]==serde_json::json!(argv)&&action["env"]==serde_json::json!(env)
        && unit["dependencies"].as_array().is_some_and(|rows|rows.iter().all(|row|matches!(row["use"].as_str(),Some("interface"|"declared"))))
}

pub(super) fn receipt_artifact(id:&str,receipt:&Value,cancelled:&dyn Fn()->bool)->bool{
    receipt["artifact"].as_str().is_some_and(|text|artifact(id,text,cancelled).is_ok()
        && receipt["interface"]==digest(format!("polyglot-tex-aux-v1\n{text}").as_bytes()))
}

fn trim_aux(character:char)->bool{
    character=='\u{feff}' || character.is_whitespace()&&character!='\u{85}'
}

fn normalize_aux(aux:&str,cancelled:&dyn Fn()->bool)->Result<String,i32>{
    if aux.len()>limits("maximumDocumentBytes"){return Err(ACTION_UNSUPPORTED);}
    let(mut labels,mut citations,mut rest)=(Vec::new(),Vec::new(),Vec::new());
    for (index,line) in aux.split('\n').enumerate(){
        if index%1024==0&&cancelled(){return Err(CANCELLED);}
        let line=line.trim_matches(trim_aux);
        if line.starts_with(r"\newlabel{"){labels.push(line);}
        else if line.starts_with(r"\bibcite{"){citations.push(line);}
        else if [r"\@writefile{toc}",r"\@writefile{lof}",r"\@writefile{lot}",r"\bibstyle{",r"\bibdata{"].iter().any(|prefix|line.starts_with(prefix)){rest.push(line);}
    }
    labels.sort_unstable();
    citations.sort_unstable();
    labels.extend(citations);
    labels.extend(rest);
    Ok(labels.join("\n"))
}

pub(super) fn artifact(id:&str,text:&str,cancelled:&dyn Fn()->bool)->Result<Value,i32>{
    path(id.strip_prefix("tex:").ok_or(ACTION_UNSUPPORTED)?)?;
    if normalize_aux(text,cancelled)?!=text{return Err(ACTION_UNSUPPORTED);}
    Ok(serde_json::json!({"unit":id,"text":text}))
}

fn error(error:semio_framework_filesystem_workspace::Error)->i32{
    if error.kind==ErrorKind::Cancelled{CANCELLED}else{2}
}

fn failure(diagnostics:String,outputs:String)->Evaluation{
    Evaluation{success:false,diagnostics,outputs,interface:None,artifact:None}
}

pub(super) fn execute(unit:&Value,sources:&Sources<'_>,artifacts:&[Value],runner:&Runner<'_>,cancelled:&dyn Fn()->bool)->Result<Evaluation,i32>{
    let (main,stem)=document(unit).ok_or(ACTION_UNSUPPORTED)?;
    let scratch=Scratch::new()?;
    let workspace=Workspace::new(&scratch.0).map_err(error)?;
    let mut staged=Vec::new();
    for name in sources.keys(){staged.push((format!("source/{}",path(name)?),sources[name]));}
    for artifact in artifacts{
        let id=artifact["unit"].as_str().and_then(|id|id.strip_prefix("tex:")).ok_or(ACTION_UNSUPPORTED)?;
        staged.push((format!("source/{}.aux",path(id)?),artifact["text"].as_str().ok_or(ACTION_UNSUPPORTED)?.as_bytes()));
    }
    let mut names=BTreeSet::new();
    if staged.iter().any(|(name,_)|scratch.0.join(name).as_os_str().len()>rules()["maximumPathBytes"].as_u64().unwrap() as usize
        || !names.insert(name.to_lowercase())){return Err(2);}
    workspace.publish_artifacts(&staged.iter().map(|(name,bytes)|(name.as_str(),*bytes)).collect::<Vec<_>>(),cancelled).map_err(error)?;
    fs::create_dir(scratch.0.join("out")).map_err(|_|2)?;
    let out=scratch.0.join("out");
    let (ok,text)=runner(&scratch.0.join("source"),&words(main,out.to_str().ok_or(2)?),unit["toolchain"]["id"].as_str().ok_or(ACTION_UNSUPPORTED)?)?;
    if cancelled(){return Err(CANCELLED);}
    if !ok{return Ok(failure(text.trim().to_owned(),digest(format!("failed:{text}").as_bytes())));}
    let mut aux=Vec::new();
    let present=workspace.observe_optional_bytes(&format!("out/{stem}.aux"),limits("maximumDocumentBytes") as u64,cancelled,&mut |part|aux.extend_from_slice(part)).map_err(error)?;
    if !present{return Ok(failure(format!("no {stem}.aux was kept"),digest(b"missing")));}
    let aux=normalize_aux(std::str::from_utf8(&aux).map_err(|_|2)?,cancelled)?;
    let bbl=first_product(&scratch.0,"out",rules()["maximumOutputs"].as_u64().unwrap(),cancelled,
        |name|name.extension().is_some_and(|extension|extension=="bbl"))?.map(|path|hash_product(&workspace,&path,cancelled)).transpose()?.unwrap_or_default();
    let pdf=hash_product(&workspace,&format!("out/{stem}.pdf"),cancelled)?;
    Ok(Evaluation{success:true,diagnostics:String::new(),outputs:digest(format!("{bbl}\n{pdf}").as_bytes()),
        interface:Some(digest(format!("polyglot-tex-aux-v1\n{aux}").as_bytes())),artifact:Some(aux)})
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
