//! 📋️ Builds and renders the report for the admitted physical source inventory.

use super::{cargo_locks,crates,derive,inventory,module_paths,peaks,policy,rust_probes};
use serde_json::{Value,json};
use std::{cmp::Ordering,collections::{HashMap,HashSet},path::Path,sync::LazyLock};

static TEXTS:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../../📖️texts/🔣️.json")).unwrap());

pub(super) fn number(value:&Value)->u64{value.as_u64().unwrap_or_default()}
pub(super) fn field(value:&Value)->&str{value.as_str().unwrap_or_default()}

pub(super) fn render(language:&str,key:&str,values:&Value)->String{
    let mut parts=field(&TEXTS["messages"][key][language]).split('{');
    let mut output=parts.next().unwrap_or_default().to_owned();
    for part in parts {
        if let Some((key,rest))=part.split_once('}') {
            if let Some(value)=values.get(key) {
                if let Some(text)=value.as_str(){output.push_str(text);}
                else if let Some(value)=value.as_f64().filter(|_|value.is_f64()){output.push_str(&value.to_string());}
                else{output.push_str(&value.to_string());}
                output.push_str(rest);
                continue;
            }
        }
        output.push('{');output.push_str(part);
    }
    output
}

fn compare(a:&Value,b:&Value)->Ordering{
    let rank=|row:&Value|if row.get("code").is_some(){u64::MAX}else{number(&row["basisPoints"])};
    (b["status"]=="over").cmp(&(a["status"]=="over"))
        .then(rank(b).cmp(&rank(a)))
        .then_with(||field(&a["subject"]).encode_utf16().cmp(field(&b["subject"]).encode_utf16()))
}

fn probe(file:&str,line:usize,rule:&str,item:&str)->Value {
    json!({"kind":"debug","code":rule,"subject":format!("{file} {item}"),"file":file,"item":item,"line":line,
        "status":"over","detail":{"alternative":policy()["probes"]["alternative"][if file.ends_with(".rs"){"rust"}else{"script"}]}})
}

fn whitespace(value:char)->bool {
    matches!(value,'\u{0009}'..='\u{000d}'|'\u{0020}'|'\u{00a0}'|'\u{1680}'|'\u{2000}'..='\u{200a}'|'\u{2028}'|'\u{2029}'|'\u{202f}'|'\u{205f}'|'\u{3000}'|'\u{feff}')
}

fn debug_matches(root:&Path,file:&str,text:&str,cache:&mut HashMap<String,bool>,emit:&mut dyn FnMut(Value),cancelled:&dyn Fn()->bool)->Option<()> {
    let rules=&policy()["probes"];
    let words=|key:&str|rules[key].as_array().into_iter().flatten().filter_map(Value::as_str);
    let rust=words("rustExtensions").any(|suffix|file.ends_with(suffix));
    let script=words("scriptExtensions").any(|suffix|file.ends_with(suffix));
    if !(rust||script)
        ||words("exemptSegments").any(|name|file.split('/').any(|part|part==name))
        ||words("exemptPrefixes").any(|prefix|file.starts_with(prefix)){return Some(());}
    let markers:Vec<_>=words("markers").filter(|word|text.contains(word)).collect();
    let statements:Vec<_>=words("statements").filter(|word|script&&text.contains(word)).collect();
    if !markers.is_empty()||!statements.is_empty(){
        let initials:Vec<_>=markers.iter().filter_map(|marker|marker.bytes().next()).collect();
        let word=|c:u8|c.is_ascii_alphanumeric()||c==b'_';
        for (at,line) in text.split('\n').enumerate(){
            if at%1024==0&&cancelled(){return None;}
            let line_number=at+1;
            let trimmed=line.trim_start_matches(whitespace);
            for statement in &statements {
                let Some(remainder)=trimmed.strip_prefix(statement)else{continue};
                let remainder=remainder.trim_start_matches(whitespace);
                let remainder=remainder.strip_prefix(';').unwrap_or(remainder).trim_start_matches(whitespace);
                let comment=remainder.strip_prefix("//").is_some_and(|comment|!comment.contains(['\n','\r','\u{2028}','\u{2029}']));
                if remainder.is_empty()||comment{
                    emit(probe(file,line_number,"statement",statement));break;
                }
            }
            if !line.as_bytes().iter().any(|byte|initials.contains(byte)){continue;}
            let mut matches:Vec<_>=markers.iter().map(|marker|line.match_indices(marker).peekable()).collect();
            let mut past=0;
            loop {
                let first=matches.iter_mut().enumerate().filter_map(|(index,one)|one.peek().map(|&(at,_)|(at,index))).min();
                let Some((at,index))=first else{break};
                let (_,marker)=matches[index].next().unwrap();
                if at>=past&&!(word(marker.as_bytes()[0])&&at>0&&word(line.as_bytes()[at-1])){
                    emit(probe(file,line_number,"marker",marker));past=at+marker.len();
                }
            }
        }
    }
    if rust {rust_probes::macros(root,file,text,cache,&mut |line,item|emit(probe(file,line,"macro",item)),cancelled)?;}
    Some(())
}

fn measurement(kind:&str,subject:&str,value:f64,limit:u64)->Option<Value>{
    let axis=if matches!(kind,"source-files"|"source-bytes"){"crate"}else{kind};
    let warning=number(&policy()["warnBasisPoints"][axis]);
    if value*10_000.<limit as f64*warning as f64{return None;}
    Some(json!({"kind":kind,"subject":subject,"value":value as i64,"limit":limit,
        "basisPoints":peaks::round(value*10_000./limit as f64) as u64,"status":if value>limit as f64{"over"}else{"near"}}))
}

fn owner(root:&Path,file:&str,cancelled:&dyn Fn()->bool)->String{
    let directory=file.rsplit_once('/').map_or(".",|(directory,_)|directory);
    let path=policy()["estimate"]["unitManifest"].as_array().into_iter().flatten().filter_map(Value::as_str)
        .fold(directory.to_owned(),|path,part|cargo_locks::join(&path,part));
    cargo_locks::parse_file(root,&path,cancelled).ok().and_then(|value|value["package"]["name"].text().map(str::to_owned)).unwrap_or_else(||directory.into())
}

fn selected_scope(scope:&str,path:&str)->bool {
    scope.is_empty()||path.strip_prefix(scope).is_some_and(|tail|tail.starts_with('/'))
}

fn memory(root:&Path,source:&inventory::Inventory,observations:&peaks::Observations,aggregates:&derive::Source<'_>,
    lookup:&mut crates::Crates<'_>,emit:&mut dyn FnMut(Value),cancelled:&dyn Fn()->bool)->Option<HashSet<String>>{
    let rules=policy();
    let mut owners=HashSet::<String>::new();
    let ceiling=number(&rules["memory"]["ceilingMegabytes"]);
    if !observations.peaks.is_empty(){
        let admitted:HashSet<_>=source.files.iter().chain(&source.manifests).map(String::as_str).collect();
        for row in &source.inputs {
            if cancelled(){return None;}
            if !row.directory&&!(admitted.contains(row.path.as_str())&&rules["memory"]["rustExtensions"].as_array()?.iter().any(|extension|row.path.ends_with(field(extension)))){continue;}
            if let Some(first)=lookup.owners(&row.path,1)?.first(){owners.insert(first.name.clone());}
            if row.directory{
                for manifest in source.manifests.iter().filter(|file|selected_scope(&row.path,file)){
                    if cancelled(){return None;}
                    if let Some(value)=lookup.read(manifest){owners.insert(value.name.clone());}
                }
            }
        }
        for owner in &owners{
            let Some(peak)=observations.peaks.get(&owner.replace('-',"_"))else{continue;};
            if let Some(mut row)=measurement("memory",owner,peak.megabytes,ceiling){
                row["origin"]=peak.origin.clone().into();
                row["atMs"]=if peak.at.fract()==0.{json!(peak.at as i64)}else{json!(peak.at)};
                if let Some(wall)=peak.wall{row["detail"]=json!({"seconds":peaks::round(wall/1000.) as i64});}
                emit(row);
            }
        }
    }
    let estimate=&rules["estimate"];
    let mut units=HashMap::<String,(usize,usize,Vec<&str>)>::new();
    let grouped=number(&estimate["groupedVariantBasisPoints"]) as usize;
    for (file,aggregate) in &aggregates.aggregates{
        if cancelled(){return None;}
        if aggregate.kind!="enum"{continue;}
        let (variants,weighted,names)=units.entry(owner(root,file,cancelled)).or_default();
        *variants+=aggregate.variants;
        *weighted+=if aggregate.keys.contains("grouped"){(aggregate.variants*grouped).div_ceil(10_000)}else{aggregate.variants};
        names.push(&aggregate.name);
    }
    let base=number(&estimate["baseMegabytes"]);
    let rate=number(&estimate["megabytesPerThousandVariants"]);
    for (unit,(variants,weighted,mut names)) in units {
        owners.insert(unit.clone());
        if observations.peaks.contains_key(&unit.replace('-',"_")){continue;}
        let value=base+(weighted as u64*rate).div_ceil(1000);
        if let Some(mut row)=measurement("estimate",&unit,value as f64,ceiling){
            names.sort_by(|a,b|a.encode_utf16().cmp(b.encode_utf16()));
            row["detail"]=json!({"variants":variants,"weighted":weighted,"aggregates":names.join(", "),"base":base,
                "rate":rate as f64/1000.,"capacity":ceiling.saturating_sub(base)*1000/rate});
            emit(row);
        }
    }
    Some(owners)
}

fn forecast(class:&str,lines:usize,dependencies:usize,records:&[peaks::Record])->(f64,f64,&'static str){
    let model=&policy()["predict"]["classes"][class];
    let base=model["baseMegabytes"].as_f64().unwrap();
    let Some(newest)=records.last()else{
        let fitted=base+model["megabytesPerKloc"].as_f64().unwrap()*(lines as f64/1000.)
            +model["megabytesPerDependency"].as_f64().unwrap()*dependencies as f64+model["marginMegabytes"].as_f64().unwrap();
        return (fitted.ceil(),base,"model");
    };
    let mut sorted:Vec<_>=records.iter().map(|record|record.megabytes).collect();sorted.sort_by(f64::total_cmp);
    let admission=peaks::admission();
    let at=(sorted.len()-1) as f64*admission["quantile"].as_f64().unwrap();
    let lower=sorted[at.floor() as usize];
    let upper=sorted[at.ceil() as usize];
    let peak=(admission["headroom"].as_f64().unwrap()*(lower+(upper-lower)*at.fract())).ceil();
    let grown=if newest.lines>0.{(peak-base).max(0.)*lines as f64/newest.lines+peak.min(base)}else{peak};
    (grown.ceil(),base,"history")
}

fn authored(crate_:&crates::Crate,closure:&crates::Closure,observations:&peaks::Observations,emit:&mut dyn FnMut(Value)){
    let rules=policy();
    let largest=closure.files.iter().take(number(&rules["crate"]["largestFiles"]) as usize)
        .map(|(path,lines)|format!("{path} ({lines})")).collect::<Vec<_>>().join(", ");
    for peak in &closure.source{
        if let Some(mut row)=measurement(peak.kind,&crate_.name,peak.value as f64,peak.limit){
            let mut detail=json!({"unit":peak.entry,"set":peak.set});
            if let Some(files)=peak.files{detail["files"]=json!(files);}
            if let Some(largest)=&peak.largest{detail["largest"]=json!(largest);}
            row["detail"]=detail;
            emit(row);
        }
    }
    let name=crate_.name.replace('-',"_");
    let estimate=|class:&str,wasm:bool|forecast(class,closure.lines,crate_.dependencies,observations.recent.get(&(name.clone(),wasm)).map_or(&[],Vec::as_slice));
    let host=estimate("host",false);let wasm=estimate("wasm32",true);
    let ((value,base,source),class)=if wasm.0>host.0{(wasm,"wasm32")}else{(host,"host")};
    if let Some(mut row)=measurement("predict",&crate_.name,value,number(&rules["predict"]["ceilingMegabytes"])){
        let target=number(&rules["memory"]["ceilingMegabytes"]);
        let parts=2.max(((value-base).max(0.)/(target as f64-base).max(1.)).ceil() as usize);
        row["detail"]=json!({"source":source,"class":class,"lines":closure.lines,"dependencies":crate_.dependencies,
            "parts":parts,"partLines":closure.lines.div_ceil(parts),"target":target,"largest":largest});
        emit(row);
    }
}

pub(super) fn measure(root:&Path,source:&inventory::Inventory,observations:peaks::Observations,page:usize,cancelled:&dyn Fn()->bool,
    progress:&mut dyn FnMut(usize),crate_progress:&mut dyn FnMut(usize,usize))->Option<Value> {
    let rules=policy();
    let maximum=number(&rules["limits"]["maximumRows"]) as usize;
    let max_file=number(&rules["limits"]["maximumFileBytes"]);
    let mut rows:Vec<Value>=Vec::new();
    let remember=|rows:&mut Vec<Value>,row:Value| {
        let index=rows.partition_point(|known|compare(known,&row)!=Ordering::Greater);
        if index<=maximum{
            if rows.len()>maximum {rows.pop();}
            rows.insert(index,row);
        }
    };
    let mut emit=|row|remember(&mut rows,row);
    let mut aggregates=derive::Source::new(root);
    let mut probe_cache=HashMap::new();
    for (at,file) in source.files.iter().enumerate(){
        if cancelled(){return None;}
        if at>0&&at%1024==0{progress(at);}
        let Some(bytes)=inventory::read_file(root,file,max_file)else{continue};
        let lines=bytes.iter().filter(|&&byte|byte==b'\n').count()+usize::from(bytes.last().is_some_and(|&byte|byte!=b'\n'));
        if let Some(row)=measurement("lines",file,lines as f64,number(&rules["lines"]["maximum"])){emit(row);}
        let text=String::from_utf8_lossy(&bytes);
        if file.ends_with(".rs"){aggregates.scan(file,&text,&mut emit,cancelled)?;}
        debug_matches(root,file,&text,&mut probe_cache,&mut emit,cancelled)?;
    }
    aggregates.ancestors(&source.files,&mut emit,cancelled)?;
    let mut lookup=crates::Crates::new(root,cancelled);
    let mut known=memory(root,source,&observations,&aggregates,&mut lookup,&mut emit,cancelled)?;
    for row in cargo_locks::check(root,&source.manifests,cancelled)?{emit(row);}
    for mount in module_paths::check(root,&module_paths::scope(root,&source.files,cancelled),cancelled)?{
        emit(json!({"kind":"module","code":"path-missing","subject":format!("{} {}",mount.file,mount.path),
            "file":mount.file,"item":mount.path,"line":mount.line,"status":"over",
            "detail":{"module":mount.module,"target":mount.candidates}}));
    }
    let mut truncated=rows.len()>maximum||source.truncated;
    rows.truncate(maximum);
    let mut over=rows.iter().filter(|row|row["status"]=="over").count();
    let mut near=rows.len()-over;
    let (crates,page,pages)=crates::page(root,source,&mut lookup,page,cancelled,crate_progress)?;
    for (crate_,closure) in crates{
        known.insert(crate_.name.clone());
        authored(&crate_,&closure,&observations,&mut |row|{
            if row["status"]=="over"{over+=1}else{near+=1;}
            remember(&mut rows,row);
        });
    }
    truncated|=over+near>maximum;
    rows.truncate(maximum);
    let mut report=json!({"version":1,"counts":{"near":near,"over":over},"rows":rows,
        "files":source.files.len(),"manifests":source.manifests.len(),"aggregates":aggregates.aggregates.len(),"crates":known.len(),"peaks":observations.peaks.len()});
    if truncated {report["truncated"]=true.into();}
    if pages>1{report["pages"]=pages.into();report["page"]=page.into();}
    Some(report)
}

pub(super) fn lines(report:&Value,language:&str)->Vec<String>{
    let p=policy();
    let mut common=json!({"warnLines":number(&p["warnBasisPoints"]["lines"]) as f64/100.,"warnMemory":number(&p["warnBasisPoints"]["memory"]) as f64/100.,
        "warnEstimate":number(&p["warnBasisPoints"]["estimate"]) as f64/100.,"lines":p["lines"]["maximum"],"memory":p["memory"]["ceilingMegabytes"],
        "files":report["files"],"manifests":report["manifests"],"crates":report["crates"]});
    let rows=report["rows"].as_array().unwrap();
    let mut rendered=Vec::new();
    if rows.is_empty(){rendered.push(render(language,"clean",&common));}
    else{
        for key in ["over","near"]{common[key]=report["counts"][key].clone();}
        for key in ["peaks","aggregates"]{common[key]=report[key].clone();}
        rendered.push(render(language,"head",&common));
        for row in rows {
            let status=render(language,if row["status"]=="over"{"status.over"}else{"status.near"},&Value::Null);
            let (key,mut values)=if let Some(code)=row["code"].as_str(){
                (format!("{}.{code}",field(&row["kind"])),json!({"file":row["file"],"item":row["item"],"line":number(&row["line"])}))
            }else{
                (format!("row.{}",field(&row["kind"])),json!({"subject":row["subject"],"value":row["value"],"limit":row["limit"],
                    "percent":(number(&row["basisPoints"])+50)/100,"origin":row["origin"].as_str().unwrap_or("?")}))
            };
            values["status"]=status.into();
            if let Some(detail)=row["detail"].as_object(){values.as_object_mut().unwrap().extend(detail.clone());}
            rendered.push(format!("  {}",render(language,&key,&values)));
        }
    }
    if report["truncated"]==true{rendered.push(render(language,"truncated",&Value::Null));}
    if report.get("pages").is_some(){rendered.push(render(language,"pages",&json!({"page":report["page"].as_u64().unwrap_or(1),"pages":report["pages"],"maximum":p["crate"]["maximumCrates"]})));}
    rendered
}
