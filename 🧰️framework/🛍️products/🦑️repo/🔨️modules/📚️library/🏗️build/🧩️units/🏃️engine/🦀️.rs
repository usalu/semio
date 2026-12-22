//! 🏭️ Runs admitted unit graphs with bounded workers and shared content-addressed receipts.

use super::{content_key,cpp,digest,dotnet,execute_wit,go,key,limits,path,python,relative,sorted,tex,texts,Evaluation,Inputs,Sources,Value,Workspace,
    CANCELLED,DEFERRED,POLICY,RULES,SCHEMAS};
use semio_framework_filesystem_workspace::ErrorKind;
use semio_framework_repo_library_build_unit_planner::{admitted::port,plan,Plan,Source};
use serde::Serialize;
use serde_json::json;
use std::collections::{BTreeMap,HashSet};
use std::path::{Path,PathBuf};
use std::time::Instant;

#[cfg(test)]
#[path="../🛠️cpp/🏃️execution/🧪️tests/🦀️.rs"]
mod cpp_tests;

#[derive(Default)]
pub struct RunOptions<'a>{
    pub only:Vec<&'a str>,pub receipts:Option<&'a str>,pub file:Option<&'a str>,pub json:bool,pub concurrency:usize,
}

#[derive(Serialize)]
struct Receipt<'a>{
    version:u8,key:&'a str,unit:&'a str,ok:bool,diagnostics:String,outputs:String,
    interface:Option<String>,exposes:Option<()>,milliseconds:u64,
    #[serde(skip_serializing_if="Option::is_none")]
    artifact:Option<&'a str>,
}

#[derive(Serialize)]
struct Row<'a>{
    id:&'a str,key:Option<String>,status:&'static str,cutoff:bool,milliseconds:u64,diagnostics:String,
}

#[derive(Default,Serialize)]
struct ResultRows<'a>{
    units:Vec<Row<'a>>,ran:usize,hit:usize,cutoff:usize,failed:usize,blocked:usize,cancelled:bool,
}

pub struct RunOutcome{pub text:String,pub failed:usize,pub blocked:usize}

fn message(language:&str,status:&str,id:&str,milliseconds:u64,diagnostics:&str)->String{
    semio_framework_runtime_language::render(POLICY["messages"]["texts"][status][language].as_str(),status,&[("unit",id),("milliseconds",&milliseconds.to_string()),("dependency",diagnostics)])
}

fn output(files:&Inputs<'_>,paths:&[(PathBuf,String)])->Result<(),i32>{
    let names=paths.iter().map(|(path,text)|Ok((relative(files.anchor,path)?,text.as_bytes())))
        .collect::<Result<Vec<_>,i32>>()?;
    files.workspace.publish_artifacts(&names.iter().map(|(name,body)|(name.as_str(),*body)).collect::<Vec<_>>(),files.cancelled).map_err(|error|match error.kind{
        ErrorKind::Cancelled=>CANCELLED,
        _=>2,
    })
}

fn cached(files:&mut Inputs<'_>,file:&Path,schema:bool)->Result<Option<Value>,i32>{
    let Some(body)=files.observe(file,limits("maximumDocumentBytes"),2)? else{return Ok(None);};
    let Ok(text)=std::str::from_utf8(&body) else{return Ok(None);};
    if schema&&SCHEMAS[3].validate_json(text).is_err(){return Ok(None);}
    Ok(serde_json::from_str(text).ok())
}

struct Observed{hash:String,bytes:Vec<u8>}

fn data(files:&mut Inputs<'_>,root:&Path,input:&str)->Result<Option<Observed>,i32>{
    Ok(files.bytes(&path(root,Path::new(input))?,limits("maximumSourceBytes"))?.map(|bytes|Observed{
        hash:digest(&bytes),bytes,
    }))
}

#[derive(Clone,Copy)]
pub enum RunMode<'a>{
    Wit,Python{toolchain:&'a str,runner:&'a python::Runner<'a>},Go{context:&'a Value,runner:&'a go::Runner<'a>},
    Cpp{plan:&'a Plan,runner:&'a cpp::Runner<'a>},Tex{toolchain:&'a str,runner:&'a tex::Runner<'a>},
    Dotnet{toolchain:&'a str,runner:&'a dotnet::Runner<'a>},
}

impl RunMode<'_>{
    fn captures_inputs(self)->bool{matches!(self,Self::Cpp{..}|Self::Tex{..}|Self::Dotnet{..})}
}

struct Facts{interface:Option<String>,outputs:String,ok:bool,artifact:Option<String>}

struct Item<'a>{
    unit:&'a Value,id:&'a str,key:String,dependencies:Vec<Value>,interface_dependencies:Vec<Value>,output_dependencies:Vec<Value>,
    receipt_path:Option<PathBuf>,latest_path:Option<PathBuf>,old:Option<Value>,latest:Option<Value>,
}

enum Job<'a>{Blocked{unit:&'a str,dependency:&'a str},Ready(Item<'a>)}

struct Computed{receipt:Value,serialized:Option<String>,artifact:Option<String>}

fn unit_sources<'a>(unit:&'a Value,captured:&'a BTreeMap<String,Observed>)->Sources<'a>{
    texts(&unit["sources"]).into_iter().map(|name|(name,captured[name].bytes.as_slice())).collect()
}

fn blocked<'a>(unit:&'a Value,facts:&BTreeMap<&str,Facts>)->Option<&'a str>{
    unit["dependencies"].as_array().unwrap().iter().find_map(|dependency|{
        let id=dependency["unit"].as_str().unwrap();
        let kind=dependency["use"].as_str().unwrap();
        (kind!="declared"&&facts.get(id).is_none_or(|fact|
            !fact.ok&&(kind!="interface"||fact.interface.is_none()))).then_some(id)
    })
}

fn prepare<'a>(unit:&'a Value,store:Option<&Path>,files:&mut Inputs<'_>,source:&Path,
    captured:&BTreeMap<String,Observed>,facts:&BTreeMap<&str,Facts>,mode:RunMode<'_>)->Result<Job<'a>,i32>{
    let id=unit["id"].as_str().unwrap();
    if let Some(dependency)=blocked(unit,facts){return Ok(Job::Blocked{unit:id,dependency});}
    let mut keys=Vec::new();
    let mut interface_dependencies=Vec::new();
    let mut output_dependencies=Vec::new();
    let mut deps=unit["dependencies"].as_array().unwrap().iter().collect::<Vec<_>>();
    deps.sort_unstable_by_key(|dep|dep["unit"].as_str().unwrap());
    for dependency in deps{
        let dep=dependency["unit"].as_str().unwrap();
        let kind=dependency["use"].as_str().unwrap();
        if kind=="declared"{keys.push(json!([dep,kind,""]));continue;}
        let fact=facts.get(dep).ok_or(2)?;
        let value=match kind{
            "implementation"=>fact.outputs.clone(),
            "interface"=>fact.interface.clone().ok_or(2)?,
            "both"=>format!("{}|{}",fact.interface.as_deref().ok_or(2)?,fact.outputs),
            _=>return Err(2),
        };
        keys.push(json!([dep,kind,value]));
        if kind!="implementation"{interface_dependencies.push(json!([dep,fact.interface]));}
        output_dependencies.push(json!([dep,fact.outputs]));
    }
    let source_keys=sorted(&unit["sources"]).into_iter().map(|name|json!([name,captured[name].hash])).collect();
    let input_keys=sorted(&unit["inputs"]).into_iter().map(|name|{
        let hash=if mode.captures_inputs(){captured.get(name).map_or_else(||"absent".into(),|input|input.hash.clone())}
            else{data(files,source,name)?.map_or_else(||"absent".into(),|input|input.hash)};
        Ok(json!([name,hash]))
    }).collect::<Result<Vec<_>,i32>>()?;
    let unit_key=content_key(unit,source_keys,input_keys,keys);
    let receipt_path=store.map(|store|store.join("receipts").join(&unit_key[..2]).join(format!("{unit_key}.json")));
    let latest_path=store.map(|store|store.join("latest").join(format!("{}.json",&digest(id.as_bytes())[..24])));
    let old=match &receipt_path{
        Some(file)=>cached(files,file,true)?.filter(|value|value["unit"]==id&&value["key"]==unit_key&&
            (value["ok"]==false||match mode{
                RunMode::Cpp{..} if unit["interface"].is_null()=>value["interface"].is_null(),
                RunMode::Cpp{..}=>value["interface"].is_string()&&value["artifact"].as_str().is_some_and(|text|cpp::artifact(text).is_ok()),
                RunMode::Go{..}=>value["interface"].is_string()&&value["artifact"].is_string(),
                RunMode::Tex{..}=>tex::receipt_artifact(id,value,files.cancelled),
                _=>value["interface"].is_string(),
            })),
        None=>None,
    };
    let latest=match &latest_path{Some(file)=>cached(files,file,false)?,None=>None};
    Ok(Job::Ready(Item{unit,id,key:unit_key,dependencies:Vec::new(),interface_dependencies,output_dependencies,
        receipt_path,latest_path,old,latest}))
}

fn evaluate(source:&Path,item:&Item<'_>,mode:RunMode<'_>,captured:&BTreeMap<String,Observed>,
    cancelled:&dyn Fn()->bool)->Result<Computed,i32>{
    if cancelled(){return Err(CANCELLED);}
    if let Some(receipt)=&item.old{return Ok(Computed{receipt:receipt.clone(),serialized:None,
        artifact:receipt["artifact"].as_str().map(str::to_owned)});}
    let began=Instant::now();
    let mut sources=unit_sources(item.unit,captured);
    if mode.captures_inputs(){
        for name in texts(&item.unit["inputs"]){
            if let Some(input)=captured.get(name){sources.insert(name,&input.bytes);}
        }
    }
    let evaluation=match mode{
        RunMode::Wit=>{
            let source_text=texts(&item.unit["sources"]).into_iter().map(|name|String::from_utf8_lossy(sources[name]).into_owned())
                .collect::<Vec<_>>();
            let (text,_,diagnostics)=execute_wit(&source_text,&[],&RULES["definitions"]["Limits"]["const"],cancelled)?;
            Evaluation{success:diagnostics.is_empty(),diagnostics,outputs:digest(text.as_bytes()),
                interface:Some(digest(format!("polyglot-wit-world-v1\n{text}").as_bytes())),artifact:None}
        }
        RunMode::Python{runner,..}=>python::execute(item.unit,&sources,&item.dependencies,runner,cancelled)?,
        RunMode::Go{runner,..}=>go::execute(item.unit,&sources,&item.dependencies,runner,cancelled)?,
        RunMode::Cpp{runner,..}=>cpp::execute(source,item.unit,&sources,&item.dependencies,runner,cancelled)?,
        RunMode::Tex{runner,..}=>tex::execute(item.unit,&sources,&item.dependencies,runner,cancelled)?,
        RunMode::Dotnet{runner,..}=>dotnet::execute(item.unit,&sources,runner,cancelled)?,
    };
    if cancelled(){return Err(CANCELLED);}
    let Evaluation{success,diagnostics,outputs,interface,artifact}=evaluation;
    let receipt=Receipt{version:1,key:&item.key,unit:item.id,ok:success,diagnostics,outputs,interface,exposes:None,
        milliseconds:(began.elapsed().as_secs_f64()*1000.).round() as u64,
        artifact:if matches!(mode,RunMode::Go{..}|RunMode::Cpp{..}|RunMode::Tex{..}){artifact.as_deref()}else{None}};
    let serialized=item.receipt_path.as_ref().map(|_|serde_json::to_string(&receipt)).transpose().map_err(|_|2)?;
    if serialized.as_ref().is_some_and(|body|body.len()>limits("maximumDocumentBytes")){return Err(2);}
    Ok(Computed{receipt:serde_json::to_value(receipt).map_err(|_|2)?,serialized,artifact})
}

fn settle<'a>(item:Item<'a>,computed:Computed,files:&Inputs<'_>,facts:&mut BTreeMap<&'a str,Facts>,
    result:&mut ResultRows<'a>)->Result<(),i32>{
    let receipt=computed.receipt;
    let face=receipt["interface"].as_str().map(|interface|{
        let exposes=receipt["exposes"].as_array();
        let direct=item.unit["interface"]["kind"].as_str().is_some_and(|kind|POLICY["interfaceKinds"][kind]["closure"]=="direct");
        let dependencies=item.interface_dependencies.into_iter().filter(|row|!direct&&exposes.is_none_or(|list|list.contains(&row[0])))
            .collect::<Vec<_>>();
        key(json!({"i":interface,"d":dependencies}))
    });
    let out=key(json!({"o":receipt["outputs"],"d":item.output_dependencies}));
    let own=json!({"interfaceClosure":face,"outputClosure":out});
    let ok=receipt["ok"]==true;
    let status=if !ok{"failed"}else if item.old.is_some(){"hit"}else{"ran"};
    let cutoff=status=="ran"&&face.is_some()&&item.latest.as_ref().is_some_and(|previous|previous["interfaceClosure"]==own["interfaceClosure"]);
    let mut pending=item.receipt_path.zip(computed.serialized).into_iter().collect::<Vec<_>>();
    if let Some(path)=item.latest_path{
        if item.latest.as_ref()!=Some(&own){pending.push((path,own.to_string()));}
    }
    if !pending.is_empty(){output(files,&pending)?;}
    facts.insert(item.id,Facts{interface:face,outputs:out,ok,artifact:computed.artifact});
    match status{"failed"=>result.failed+=1,"hit"=>result.hit+=1,_=>result.ran+=1}
    result.cutoff+=usize::from(cutoff);
    let milliseconds=if status=="hit"{0}else{receipt["milliseconds"].as_u64().unwrap()};
    result.units.push(Row{id:item.id,key:Some(item.key),status,cutoff,milliseconds,diagnostics:receipt["diagnostics"].as_str().unwrap().to_owned()});
    Ok(())
}

fn prepare_dependencies(item:&mut Item<'_>,mode:RunMode<'_>,facts:&mut BTreeMap<&str,Facts>,units:&BTreeMap<&str,&Value>,
    captured:&BTreeMap<String,Observed>,cancelled:&dyn Fn()->bool)->Result<(),i32>{
    if item.old.is_some(){return Ok(());}
    for dep in item.unit["dependencies"].as_array().unwrap(){
        if dep["use"]!="interface"&&!(matches!(mode,RunMode::Cpp{..})&&dep["use"]=="both"){continue;}
        let id=dep["unit"].as_str().unwrap();
        let fact=facts.get_mut(id).ok_or(2)?;
        if fact.artifact.is_none()&&matches!(mode,RunMode::Python{..}){
            let unit=units[id];
            fact.artifact=Some(python::artifact(unit,&unit_sources(unit,captured),cancelled)?);
        }
        let artifact=fact.artifact.as_ref().ok_or(2)?;
        item.dependencies.push(match mode{
            RunMode::Cpp{..}=>cpp::artifact(artifact)?,
            RunMode::Tex{..}=>tex::artifact(id,artifact,cancelled)?,
            _=>Value::String(artifact.clone()),
        });
    }
    Ok(())
}

/// 🏃️ Captures source bytes once, executes the selected units and retains receipts in the original shared format.
pub fn run(root:&Path,source:&Path,inventory:Vec<String>,options:RunOptions<'_>,mode:RunMode<'_>,language:&str,
    cancelled:&(dyn Fn()->bool+Sync),progress:&mut dyn FnMut(Option<&str>))->Result<RunOutcome,i32>{
    if !source.starts_with(root){return Err(DEFERRED);}
    let dotnet=matches!(mode,RunMode::Dotnet{..});
    if dotnet&&options.receipts.is_some(){return Err(DEFERRED);}
    let workspace=Workspace::new(root).map_err(|_|DEFERRED)?;
    let mut files=Inputs{workspace,anchor:root,remaining:limits("maximumTotalBytes"),cancelled};
    let store=options.receipts.map(|name|path(root,Path::new(name))).transpose()?;
    let report=options.file.map(|name|path(root,Path::new(name))).transpose()?;
    if let Some(report)=&report{
        let source_report=inventory.iter().any(|name|super::same_path(&source.join(name),report));
        let mapped_report=match mode{
            RunMode::Go{context,..}=>context["replacements"].as_array().is_some_and(|rows|rows.iter().any(|row|
                row[1].as_str().is_some_and(|name|super::same_path(&source.join(name),report)))),
            _=>false,
        };
        if store.as_ref().is_some_and(|store|report.starts_with(store))||source_report||mapped_report{return Err(DEFERRED);}
        semio_framework_filesystem_workspace::validate_relative(&relative(root,report)?).map_err(|_|DEFERRED)?;
    }
    let concurrency=options.concurrency.max(1);
    if concurrency>limits("maximumConcurrency"){return Err(DEFERRED);}
    let mut captured=BTreeMap::new();
    let language_source=match mode{
        RunMode::Wit=>Some(Source::Wit),RunMode::Python{toolchain,..}=>Some(Source::Python(toolchain)),RunMode::Go{context,..}=>Some(Source::Go(context)),
        RunMode::Tex{toolchain,..}=>Some(Source::Tex(toolchain)),RunMode::Cpp{..}=>None,
        RunMode::Dotnet{toolchain,..}=>Some(Source::Dotnet(toolchain)),
    };
    let go=matches!(mode,RunMode::Go{..});
    let owned_plan;
    let plan=if let RunMode::Cpp{plan,..}=mode{plan}else{
        owned_plan=plan(inventory,language_source.unwrap(),|name|{
            let observed=data(&mut files,source,name)?.ok_or(DEFERRED)?;
            let text=String::from_utf8_lossy(&observed.bytes).into_owned();
            captured.insert(name.to_owned(),observed);
            Ok(text)
        },port()["maximumBytes"].as_u64().unwrap() as usize,port()["maximumItemDepth"].as_u64().unwrap() as usize,cancelled)?;
        &owned_plan
    };
    let mut order=plan.ordered_units_with_layers().collect::<Vec<_>>();
    let mut needed:HashSet<&str>=options.only.into_iter().collect();
    if !needed.iter().all(|id|order.iter().any(|(_,unit)|unit["id"]==*id)){return Err(DEFERRED);}
    if !needed.is_empty(){
        for (_,unit) in order.iter().rev(){
            if needed.contains(unit["id"].as_str().unwrap()){
                for dependency in unit["dependencies"].as_array().unwrap(){
                    needed.insert(dependency["unit"].as_str().unwrap());
                }
            }
        }
        order.retain(|(_,unit)|needed.contains(unit["id"].as_str().unwrap()));
    }
    if go&&order.iter().any(|(_,unit)|!go::recognized(unit)){return Err(DEFERRED);}
    if matches!(mode,RunMode::Cpp{..})&&order.iter().any(|(_,unit)|!cpp::recognized(unit)){return Err(DEFERRED);}
    if matches!(mode,RunMode::Tex{..})&&order.iter().any(|(_,unit)|!tex::recognized(unit)){return Err(DEFERRED);}
    if dotnet&&order.iter().any(|(_,unit)|!dotnet::recognized(unit)){return Err(DEFERRED);}
    let units=order.iter().map(|(_,unit)|(unit["id"].as_str().unwrap(),*unit)).collect::<BTreeMap<_,_>>();
    let retained=order.iter().flat_map(|(_,unit)|texts(&unit["sources"])).collect::<HashSet<_>>();
    let inputs=if mode.captures_inputs(){order.iter().flat_map(|(_,unit)|texts(&unit["inputs"])).collect::<HashSet<_>>()}else{HashSet::new()};
    captured.retain(|path,_|retained.contains(path.as_str())||inputs.contains(path.as_str()));
    for path in retained{
        if !captured.contains_key(path){
            let read=data(&mut files,source,path)?.ok_or(DEFERRED)?;
            captured.insert(path.into(),read);
        }
    }
    for name in inputs{
        if !captured.contains_key(name){
            match data(&mut files,source,name)?{
                Some(observed)=>{captured.insert(name.into(),observed);}
                None if dotnet=>return Err(DEFERRED),
                None=>{},
            }
        }
    }

    if dotnet {
        for (name,input) in &captured {
            dotnet::validate_configuration(name,&input.bytes,cancelled).map_err(|code|if code==CANCELLED{CANCELLED}else{DEFERRED})?;
        }
    }
    progress(None);
    let mut facts=BTreeMap::new();
    let mut result=ResultRows::default();
    for layer in order.chunk_by(|left,right|left.0==right.0){
        for batch in layer.chunks(concurrency){
            if cancelled(){return Err(CANCELLED);}
            let mut work=Vec::new();
            for (_,unit) in batch{
                let mut job=prepare(unit,store.as_deref(),&mut files,source,&captured,&facts,mode)?;
                if let Job::Ready(item)=&mut job{
                    if !matches!(mode,RunMode::Wit){
                        prepare_dependencies(item,mode,&mut facts,&units,&captured,cancelled)?;
                    }
                }
                work.push(job);
            }
            let run=|job:&Job<'_>|match job{
                Job::Blocked{..}=>Ok(None),
                Job::Ready(item)=>evaluate(source,item,mode,&captured,cancelled).map(Some),
            };
            let parallel=!matches!(mode,RunMode::Wit)&&work.iter().filter(|job|
                matches!(job,Job::Ready(item) if item.old.is_none())).count()>1;
            let results:Vec<_>=if parallel{
                std::thread::scope(|scope|{
                    let workers=work.iter().map(|job|scope.spawn(||run(job))).collect::<Vec<_>>();
                    workers.into_iter().map(|worker|worker.join().unwrap_or(Err(2))).collect()
                })
            }else{work.iter().map(run).collect()};
            for (job,computed) in work.into_iter().zip(results){
                if cancelled(){return Err(CANCELLED);}
                match (job,computed?){
                    (Job::Ready(item),Some(computed))=>settle(item,computed,&files,&mut facts,&mut result)?,
                    (Job::Blocked{unit,dependency},None)=>{
                        result.blocked+=1;
                        result.units.push(Row{id:unit,key:None,status:"blocked",cutoff:false,milliseconds:0,diagnostics:dependency.into()});
                    }
                    _=>return Err(2),
                }
                if !options.json{
                    let row=result.units.last().unwrap();
                    progress(Some(&message(language,if row.cutoff{"cutoff"}else{row.status},row.id,row.milliseconds,&row.diagnostics)));
                }
            }
        }
    }
    if cancelled(){return Err(CANCELLED);}
    if let Some(report)=report{
        let document=if mode.captures_inputs(){serde_json::to_string_pretty(&result)}else{serde_json::to_string(&result)}.map_err(|_|2)?;
        output(&files,&[(report,document)])?;
    }
    let text=if options.json{serde_json::to_string_pretty(&result).map_err(|_|2)?}else{
        POLICY["messages"]["texts"]["done"][language].as_str().unwrap().replace("{ran}",&result.ran.to_string())
            .replace("{hit}",&result.hit.to_string()).replace("{cutoff}",&result.cutoff.to_string())
            .replace("{failed}",&result.failed.to_string())
    };
    Ok(RunOutcome{text,failed:result.failed,blocked:result.blocked})
}
