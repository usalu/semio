//! 🐹️ Projects the registered Go context and admitted overlay into compilation units.

use super::{directory, unavailable, CANCELLED, POLICY};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Bound::{Included,Unbounded};

#[path = "📖️source/🦀️.rs"]
mod source;
#[path = "🪆️overlay/🦀️.rs"]
pub(super) mod overlay;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Context {
    goos: String,
    goarch: String,
    go_minor: usize,
    cgo: bool,
    tags: Vec<String>,
}

#[derive(Default)]
struct Package<'a> {
    dir: &'a str,
    module: usize,
    name: String,
    sources: Vec<&'a str>,
    auxiliary: Vec<&'a str>,
    tests: Vec<&'a str>,
    imports: BTreeSet<String>,
    test_imports: BTreeSet<String>,
    embeds: BTreeSet<String>,
    test_embeds: BTreeSet<String>,
    cgo: bool,
}

fn within(path: &str, parent: &str) -> bool {
    parent.is_empty() || path == parent || path.strip_prefix(parent).is_some_and(|tail| tail.starts_with('/'))
}

fn standard(path: &str) -> bool { !path.split('/').next().unwrap().contains('.') }

fn physical<'a>(replacements: &HashMap<&str,&'a str>, path: &'a str) -> &'a str {
    replacements.get(path).copied().unwrap_or(path)
}

fn skipped(segment: &str) -> bool {
    segment.starts_with(['.', '_']) || POLICY["go"]["skipDirectories"].as_array().unwrap().iter().any(|entry| entry == segment)
}

fn packages<'a>(files: &'a BTreeSet<&'a str>, mut read: impl FnMut(&str)->Result<String,i32>, context: &Context,
    cancelled: &dyn Fn()->bool) -> Result<(Vec<(&'a str,source::Module)>,BTreeMap<String,Package<'a>>),i32> {
    let mut modules = Vec::new();
    let mut boundaries = HashMap::new();
    for path in files.iter().filter(|path| path.rsplit('/').next()==Some("go.mod")) {
        if cancelled() { return Err(CANCELLED); }
        let module = source::module(&read(path)?);
        let index = (!module.path.is_empty()).then_some(modules.len());
        boundaries.insert(directory(path),index);
        if index.is_some() { modules.push((directory(path),module)); }
    }
    if modules.iter().map(|(_, module)| &module.path).collect::<HashSet<_>>().len()!=modules.len() { return Err(unavailable()); }
    let mut grouped: BTreeMap<&str,Package<'_>> = BTreeMap::new();
    for &path in files {
        if cancelled() { return Err(CANCELLED); }
        let (dir, base) = path.rsplit_once('/').unwrap_or(("",path));
        if base.starts_with(['.','_']) || !source::filename(base,context) { continue; }
        let go = base.ends_with(".go");
        if !go && !base.rsplit_once('.').is_some_and(|(_, ext)| POLICY["go"]["auxiliaryExtensions"].as_array().unwrap().iter()
            .any(|value|value.as_str().and_then(|value|value.strip_prefix('.'))==Some(ext))) { continue; }
        let mut ancestor = dir;
        let module = loop {
            if let Some(index) = boundaries.get(ancestor) { break *index; }
            if ancestor.is_empty() || skipped(ancestor.rsplit('/').next().unwrap()) { break None; }
            ancestor = directory(ancestor);
        };
        let Some(module) = module else { continue; };
        let group = grouped.entry(dir).or_insert_with(||Package{dir,module,..Default::default()});
        if !go { group.auxiliary.push(path); continue; }
        let text = read(path)?;
        let facts = source::file(&text,context);
        let cgo = facts.imports.contains("C");
        if !facts.permitted || (cgo && !context.cgo) { continue; }
        if base.ends_with("_test.go") {
            if group.tests.is_empty() && group.sources.is_empty() {
                group.name = facts.package.strip_suffix("_test").unwrap_or(facts.package).into();
            }
            group.tests.push(path);
            group.test_imports.extend(facts.imports);
            group.test_embeds.extend(facts.embeds);
        } else {
            if group.sources.is_empty() { group.name = facts.package.into(); }
            group.sources.push(path);
            group.cgo |= cgo;
            group.imports.extend(facts.imports);
            group.embeds.extend(facts.embeds);
        }
    }
    let mut by_import = BTreeMap::new();
    for (dir, group) in grouped {
        if group.sources.is_empty() && group.tests.is_empty() { continue; }
        let (root, module) = &modules[group.module];
        let relative = dir.strip_prefix(root).unwrap_or(dir).trim_start_matches('/');
        let import = if relative.is_empty() { module.path.clone() } else { format!("{}/{relative}",module.path) };
        if by_import.insert(import,group).is_some() { return Err(unavailable()); }
    }
    Ok((modules, by_import))
}

fn compile_modes<'a>(packages: &'a BTreeMap<String, Package<'_>>, cancelled: &dyn Fn()->bool) -> Result<HashSet<&'a str>,i32> {
    let mut pending = HashMap::new();
    let mut dependents: HashMap<&str,Vec<&str>> = HashMap::new();
    let mut ready = Vec::new();
    for (name, row) in packages {
        if cancelled() { return Err(CANCELLED); }
        if row.name=="main" || row.sources.is_empty() || row.cgo || !row.auxiliary.is_empty() || !row.embeds.is_empty() { continue; }
        let imports: Vec<_> = row.imports.iter().map(String::as_str).filter(|path| *path!="unsafe" && *path!=name).collect();
        if imports.iter().any(|path| !packages.contains_key(*path) && !standard(path)) { continue; }
        let known: Vec<_> = imports.into_iter().filter(|path| packages.contains_key(*path)).collect();
        if known.is_empty() { ready.push(name.as_str()); }
        pending.insert(name.as_str(),known.len());
        for path in known { dependents.entry(path).or_default().push(name); }
    }
    let mut compiled = HashSet::new();
    while let Some(name) = ready.pop() {
        if cancelled() { return Err(CANCELLED); }
        compiled.insert(name);
        for &dependent in dependents.get(name).into_iter().flatten() {
            let remaining = pending.get_mut(dependent).unwrap();
            *remaining -= 1;
            if *remaining == 0 { ready.push(dependent); }
        }
    }
    Ok(compiled)
}

fn dependencies(name: &str, row: &Package<'_>, test: bool, packages: &BTreeMap<String,Package<'_>>, modules: &[(&str,source::Module)]) -> (Vec<Value>,BTreeSet<String>) {
    let mut edges = BTreeSet::new();
    let mut external = BTreeSet::new();
    let imports = if test { &row.test_imports } else { &row.imports };
    if test && !row.sources.is_empty() { edges.insert(format!("go:{name}")); }
    for item in imports {
        if item=="C" || item=="unsafe" || item==name { continue; }
        if packages.get(item).is_some_and(|target| target.name!="main") { edges.insert(format!("go:{item}")); continue; }
        if !packages.contains_key(item) && modules.iter().any(|(_, module)|within(item,&module.path)) {
            external.insert(format!("go-missing:{item}"));
            continue;
        }
        if standard(item) { continue; }
        let identity = std::iter::once(&modules[row.module].1).chain(modules.iter().enumerate()
            .filter(|(index,_)|*index!=row.module).map(|(_,(_,module))|module)).find_map(|module| {
            let (path,version) = module.requires.iter().rev().filter(|(path,_)|within(item,path))
                .max_by_key(|(path,_)|path.len())?;
            let replacement = module.replaces.iter().find(|(from,_,_)|from==path)
                .map_or_else(String::new,|(_,replacement,version)|format!("=>{replacement}@{version}"));
            Some(format!("go-module:{path}@{version}{replacement}"))
        });
        external.insert(identity.unwrap_or_else(||format!("go-unresolved:{item}")));
    }
    let kind=if test {"implementation"} else {"interface"};
    (edges.into_iter().map(|id|json!({"unit":id,"use":kind})).collect(),external)
}

fn segment_matches(pattern: &str, path: &str) -> bool {
    let mut pattern = pattern.chars().peekable();
    let mut path = path.chars().peekable();
    let mut star = None;
    while let Some(&next) = path.peek() {
        match pattern.peek() {
            Some('*') => { pattern.next(); star = Some((pattern.clone(),path.clone())); }
            Some(&value) if value=='?' || value==next => { pattern.next(); path.next(); }
            _ => {
                let Some((after_star,retry)) = star.as_mut() else { return false; };
                retry.next();
                path=retry.clone();
                pattern=after_star.clone();
            }
        }
    }
    pattern.all(|character|character=='*')
}

fn embed<'a>(patterns:&BTreeSet<String>, directory:&str, files:&BTreeSet<&'a str>, cancelled:&dyn Fn()->bool) -> Result<BTreeSet<&'a str>,i32> {
    let mut matched=BTreeSet::new();
    if patterns.is_empty() { return Ok(matched); }
    let base=if directory.is_empty() {String::new()} else {format!("{directory}/")};
    for raw in patterns {
        let (all, pattern)=raw.strip_prefix("all:").map_or((false,raw.as_str()),|value|(true,value));
        if pattern.contains(['[',']','\n','\r']) { return Err(unavailable()); }
        for &path in files.range::<str,_>((Included(base.as_str()),Unbounded)) {
            if cancelled() { return Err(CANCELLED); }
            let Some(relative) = path.strip_prefix(&base) else { break; };
            let mut candidates=relative.split('/');
            if pattern.split('/').all(|segment|candidates.next().is_some_and(|path|segment_matches(segment,path)))
                && (all || candidates.all(|part|!part.starts_with(['.','_']))) { matched.insert(path); }
        }
    }
    Ok(matched)
}

pub(super) fn plan(paths: Vec<String>, mut read: impl FnMut(&str)->Result<String,i32>, request: &Value,
    cancelled: &dyn Fn()->bool) -> Result<(Value,Value,usize),i32> {
    let context:Context=serde_json::from_value(request["context"].clone()).map_err(|_|2)?;
    let source_tool=request["toolchain"].as_str().ok_or(2)?;
    let mut replacements=HashMap::new();
    for row in request["replacements"].as_array().ok_or(2)? {
        if cancelled() { return Err(CANCELLED); }
        let from=row[0].as_str().ok_or(2)?;
        let to=row[1].as_str().ok_or(2)?;
        if replacements.insert(from,to).is_some() { return Err(unavailable()); }
    }
    let real=|path|physical(&replacements,path);
    let files:BTreeSet<_>=paths.iter().map(String::as_str).collect();
    let (modules,packages)=packages(&files,|path|read(replacements.get(path).copied().unwrap_or(path)),&context,cancelled)?;
    let compiled=compile_modes(&packages,cancelled)?;
    let mut units=Vec::new();
    let mut tags=context.tags.clone();
    tags.sort_unstable();
    for (name,row) in &packages {
        if cancelled() { return Err(CANCELLED); }
        let (root,module)=&modules[row.module];
        let main=row.name=="main";
        let version=if module.version.is_empty() {"unknown"} else {module.version.as_str()};
        let mut parts=vec![format!("lang=go{version}"),format!("goos={}",context.goos),format!("goarch={}",context.goarch),format!("cgo={}",context.cgo)];
        parts.extend(tags.iter().map(|tag|format!("tag={tag}")));
        let toolchain=json!({"id":source_tool,"parts":parts});
        for test in [false,true] {
            if if test {row.tests.is_empty()} else {row.sources.is_empty()} { continue; }
            let (dependencies,externals)=dependencies(name,row,test,&packages,&modules);
            let root=if root.is_empty() {"."} else {root};
            let cgo=if context.cgo {"1"} else {"0"};
            let mut env=json!({"CGO_ENABLED":cgo,"GOARCH":context.goarch,"GOFLAGS":"-mod=readonly","GOOS":context.goos});
            let output=if main {"bin"} else {"pkg.a"};
            let mut inputs=embed(if test {&row.test_embeds} else {&row.embeds},row.dir,&files,cancelled)?;
            let (id,kind,label,sources,inputs,interface,outputs,argv)=if test {
                let base=if row.dir.is_empty() {"testdata/".to_string()} else {format!("{}/testdata/",row.dir)};
                for &path in files.range::<str,_>((Included(base.as_str()),Unbounded)).take_while(|path|path.starts_with(&base)) { inputs.insert(path); }
                (format!("go:{name}#test"),"test",format!("{name} (test)"),row.tests.iter().map(|path|real(path)).collect::<Vec<_>>(),
                    inputs.into_iter().map(real).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>(),Value::Null,vec![],
                    json!(["go","-C",root,"test","-trimpath","-count=1",name]))
            } else {
                let face=if main {Value::Null} else {json!({"kind":"go-export-data"})};
                (format!("go:{name}"),if main {"binary"} else {"library"},name.clone(),
                    row.sources.iter().chain(&row.auxiliary).map(|path|real(path)).collect(),
                    inputs.into_iter().filter(|path|!row.sources.contains(path)).map(real).collect(),face,vec![output],
                    json!(["go","-C",root,"build","-trimpath","-o",format!("{{out}}/{output}"),name]))
            };
            if !test && compiled.contains(name.as_str()) {
                let language=module.version.split('.').take(2).collect::<Vec<_>>();
                let language=if language.len()==2 {format!("go{}",language.join("."))} else {"go1.21".into()};
                let std=row.imports.iter().filter(|path|*path!="unsafe" && !packages.contains_key(*path) && standard(path)).map(String::as_str).collect::<Vec<_>>().join(",");
                env["SEMIO_GO_MODE"]=json!("compile");
                env["SEMIO_GO_IMPORT_PATH"]=json!(name);
                env["SEMIO_GO_LANG"]=json!(language);
                env["SEMIO_GO_STD"]=json!(std);
            } else {
                env["SEMIO_GO_MODE"]=json!("build");
                env["SEMIO_BAZEL_INPUTS"]=json!("sources");
            }
            let mut sources=sources;
            sources.sort_unstable();
            units.push((row.dir,test,json!({"id":id,"language":"go","kind":kind,"label":label,"sources":sources,"inputs":inputs,"dependencies":dependencies,
                "externals":externals,"interface":interface,"outputs":outputs,"toolchain":toolchain,"action":{"argv":argv,"env":env}})));
        }
    }
    units.sort_unstable_by_key(|(directory,test,_)|(*directory,*test));
    let units:Vec<_>=units.into_iter().map(|(_,_,unit)|unit).collect();
    let indices:HashMap<_,_>=units.iter().enumerate().map(|(index,unit)|(unit["id"].as_str().unwrap(),index)).collect();
    let dependencies:Vec<Vec<_>>=units.iter().map(|unit|{
        if cancelled() { return Err(CANCELLED); }
        let inputs=unit["inputs"].as_array().unwrap();
        if inputs.iter().collect::<HashSet<_>>().len()!=inputs.len() { return Err(unavailable()); }
        unit["dependencies"].as_array().unwrap().iter().map(|edge|{
            let index=*indices.get(edge["unit"].as_str().unwrap()).ok_or_else(unavailable)?;
            if edge["use"]=="interface" && units[index]["interface"].is_null() { return Err(unavailable()); }
            Ok(index)
        }).collect()
    }).collect::<Result<_,_>>()?;
    let edges=dependencies.iter().map(Vec::len).sum();
    Ok((json!({"version":1,"units":units}),json!(dependencies),edges))
}
