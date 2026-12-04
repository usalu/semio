//! 🪆️ Discovers the physical canonical Go sources that a tracked units plan consumes.

use super::{source, unavailable, CANCELLED};
use semio_framework_schema_validator::{OwnedJsonSchemaValidator,ValidationControl};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

const SCHEMA:&str=include_str!("../../../../🔍️discovery/🐹️go-layout/🧬️schema/🔣️.json");
static CONTRACT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect("canonical Go layout schema"));
static VALIDATOR:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||
    OwnedJsonSchemaValidator::compile(&CONTRACT["$defs"]["Layout"].to_string()).expect("canonical Go layout"));

#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Layout {
    tests_directory:String,
    implementation_filename:String,
    packages_directory:String,
    language_directory:String,
    opaque_directory_names:HashSet<String>,
    source_directory_names:HashSet<String>,
}

fn metadata(path:&Path) -> Result<Option<Metadata>,i32> {
    match fs::symlink_metadata(path) {
        Ok(stat)=>Ok(Some(stat)),
        Err(error) if matches!(error.kind(),io::ErrorKind::NotFound|io::ErrorKind::NotADirectory)=>Ok(None),
        Err(_)=>Err(unavailable()),
    }
}

fn inside(path:&Path,root:&Path) -> Option<String> {
    let relative=path.strip_prefix(root).ok()?;
    let mut parts=Vec::new();
    for component in relative.components() {
        let Component::Normal(name)=component else { return None; };
        let name=name.to_str()?;
        if name.contains(['\\',':','\0']) { return None; }
        parts.push(name);
    }
    Some(parts.join("/"))
}

fn physical(path:&Path)->Result<(),i32> {
    if path.canonicalize().ok().as_deref()!=Some(path) { return Err(unavailable()); }
    Ok(())
}

fn parse_layout(document:&Value)->Result<Layout,i32> {
    let maximum=CONTRACT["$defs"]["NativeValidation"]["const"]["maximumNodes"].as_u64().unwrap() as usize;
    VALIDATOR.validate_json_with_control(&document.to_string(),&ValidationControl::new(maximum)).map_err(|_|unavailable())?;
    let layout:Layout=serde_json::from_value(document.clone()).map_err(|_|unavailable())?;
    if layout.opaque_directory_names.contains(&layout.tests_directory) ||
        layout.source_directory_names.contains(&layout.tests_directory) ||
        !layout.opaque_directory_names.is_disjoint(&layout.source_directory_names) ||
        !layout.opaque_directory_names.contains(&layout.packages_directory) {
        return Err(unavailable());
    }
    Ok(layout)
}

struct Scan<'a> {
    root:&'a Path,
    layout:Layout,
    entries:usize,
    header_limit:usize,
    header_bytes:usize,
    path_limit:usize,
    map:BTreeMap<String,String>,
    stopped:&'a dyn Fn()->bool,
}

impl Scan<'_> {
    fn step(&mut self)->Result<(),i32> {
        if (self.stopped)() { return Err(CANCELLED); }
        self.entries=self.entries.checked_sub(1).ok_or_else(unavailable)?;
        Ok(())
    }

    fn header(&mut self,path:&Path)->Result<(String,bool),i32> {
        self.step()?;
        physical(path)?;
        let mut file=File::open(path).map_err(|_|unavailable())?;
        let before=file.metadata().map_err(|_|unavailable())?;
        let mut bytes=Vec::new();
        let limit=self.header_limit.min(self.header_bytes);
        (&mut file).take(limit as u64+1).read_to_end(&mut bytes).map_err(|_|unavailable())?;
        self.header_bytes=self.header_bytes.checked_sub(bytes.len()).ok_or_else(unavailable)?;
        if (self.stopped)() { return Err(CANCELLED); }
        let after=file.metadata().map_err(|_|unavailable())?;
        if !before.is_file() || before.len()!=after.len() || before.modified().ok()!=after.modified().ok() { return Err(unavailable()); }
        physical(path)?;
        Ok((String::from_utf8_lossy(&bytes).into_owned(),bytes.len()>limit))
    }

    fn package(&mut self,path:&Path)->Result<Option<String>,i32> {
        let (header,truncated)=self.header(path)?;
        let name=source::package_name(&header);
        if truncated && name.is_none_or(|name|name.as_bytes().as_ptr_range().end==header.as_bytes().as_ptr_range().end) { return Err(unavailable()); }
        Ok(name.map(ToOwned::to_owned))
    }

    fn directories(&mut self,directory:&Path)->Result<Vec<PathBuf>,i32> {
        self.step()?;
        physical(directory)?;
        let mut paths=Vec::new();
        for item in fs::read_dir(directory).map_err(|_|unavailable())? {
            self.step()?;
            let item=item.map_err(|_|unavailable())?;
            if item.file_type().map_err(|_|unavailable())?.is_dir() { paths.push(item.path()); }
        }
        physical(directory)?;
        paths.sort_unstable();
        Ok(paths)
    }

    fn insert(&mut self,module:&Path,owner:&Path,path:&Path,test:bool)->Result<(),i32> {
        let source=inside(path,self.root).ok_or_else(unavailable)?;
        let module_input=if let Some(path)=inside(path,module) {path} else {
            let module=inside(module,self.root).ok_or_else(unavailable)?;
            let origin:Vec<_>=module.split('/').filter(|part|!part.is_empty()).collect();
            let input:Vec<_>=source.split('/').collect();
            let shared=origin.iter().zip(&input).take_while(|(left,right)|left==right).count();
            std::iter::repeat_n("..",origin.len()-shared).chain(input.into_iter().skip(shared)).collect::<Vec<_>>().join("/")
        };
        let digest=semio_framework_hash::sha256_hex(module_input.as_bytes());
        let suffix=if test {"_test"} else {""};
        let target=owner.join(format!("zz_semio_{}{suffix}.go",&digest[..16]));
        if metadata(&target)?.is_some() { return Err(unavailable()); }
        let virtual_path=inside(&target,self.root).ok_or_else(unavailable)?;
        if [&source,&virtual_path].iter().any(|path|path.is_empty() || path.encode_utf16().count()>self.path_limit) {
            return Err(unavailable());
        }
        if self.map.insert(virtual_path,source.clone()).is_some_and(|prior|prior!=source) { return Err(unavailable()); }
        Ok(())
    }

    fn cases(&mut self,module:&Path,owner:&Path,directory:&Path,subject:Option<&str>)->Result<(),i32> {
        for case in self.directories(directory)? {
            let source=case.join(&self.layout.implementation_filename);
            if !metadata(&source)?.is_some_and(|stat|stat.is_file()) { continue; }
            let package=self.package(&source)?;
            let include=match subject {
                None=>package.as_deref()!=CONTRACT["$defs"]["Protocol"]["const"]["hostAdapterPackage"].as_str(),
                Some(subject)=>package.as_deref().is_some_and(|name|name==subject || name.strip_suffix("_test")==Some(subject)),
            };
            if include { self.insert(module,owner,&source,true)?; }
        }
        Ok(())
    }

    fn module(&mut self,module:&Path,tests:bool)->Result<(),i32> {
        let mut pending=vec![(module.to_path_buf(),module.to_path_buf())];
        while let Some((directory,owner))=pending.pop() {
            for path in self.directories(&directory)? {
                let name=path.file_name().and_then(|name|name.to_str()).ok_or_else(unavailable)?;
                if matches!(name,".git"|"node_modules"|"target"|"vendor") || self.layout.opaque_directory_names.contains(name) { continue; }
                if let Some(boundary)=metadata(&path.join("go.mod"))? {
                    if boundary.is_symlink() { return Err(unavailable()); }
                    continue;
                }
                if self.layout.source_directory_names.contains(name) {
                    let source=path.join(&self.layout.implementation_filename);
                    if metadata(&source)?.is_some_and(|stat|stat.is_file()) { self.insert(module,&owner,&source,false)?; }
                    pending.push((path,owner.clone()));
                } else if name==self.layout.tests_directory {
                    if tests { self.cases(module,&owner,&path,None)?; }
                } else { pending.push((path.clone(),path)); }
            }
        }
        if !tests || module.file_name().and_then(|name|name.to_str())!=Some(self.layout.language_directory.as_str()) { return Ok(()); }
        let Some(packages)=module.parent().filter(|path|path.file_name().and_then(|name|name.to_str())==Some(self.layout.packages_directory.as_str())) else { return Ok(()); };
        let subject=module.join(&self.layout.implementation_filename);
        if !metadata(&subject)?.is_some_and(|stat|stat.is_file()) { return Ok(()); }
        let Some(subject)=self.package(&subject)? else { return Ok(()); };
        let Some(owner)=packages.parent() else { return Err(unavailable()); };
        let cases=owner.join(&self.layout.tests_directory);
        if inside(&cases,self.root).is_none() { return Ok(()); }
        if !metadata(&cases)?.is_some_and(|stat|stat.is_dir()) { return Ok(()); }
        self.cases(module,module,&cases,Some(&subject))
    }

    fn replacement_modules(&mut self,module:&Path)->Result<Vec<PathBuf>,i32> {
        let file=module.join("go.mod");
        if !metadata(&file)?.is_some_and(|stat|stat.is_file()) { return Err(unavailable()); }
        let (manifest,truncated)=self.header(&file)?;
        if truncated { return Err(unavailable()); }
        let mut block=false;
        let mut roots=Vec::new();
        for line in manifest.lines().map(|line|line.split("//").next().unwrap().trim()) {
            if line.strip_prefix("replace").is_some_and(|rest|rest.trim()=="(") { block=true; continue; }
            if block && line==")" { block=false; continue; }
            let directive=if block {line} else if let Some(line)=line.strip_prefix("replace ") {line} else {continue;};
            let mut fields=directive.split_whitespace();
            if fields.find(|field|*field=="=>").is_none() { continue; }
            let Some(replacement)=fields.next().filter(|item|Path::new(item).is_absolute() || item.starts_with('.')) else { continue; };
            let mut resolved=PathBuf::new();
            for component in module.join(replacement).components() {
                match component {
                    Component::ParentDir=>{resolved.pop();},
                    Component::CurDir=>(),
                    component=>resolved.push(component),
                }
            }
            let relative=inside(&resolved,self.root).ok_or_else(unavailable)?;
            let mut candidate=self.root.to_path_buf();
            let mut present=true;
            for segment in relative.split('/').filter(|segment|!segment.is_empty()) {
                self.step()?;
                candidate.push(segment);
                match metadata(&candidate)? {
                    Some(stat) if stat.is_dir()=>(),
                    Some(stat) if stat.is_symlink()=>return Err(unavailable()),
                    _=>{present=false; break;},
                }
            }
            if present && metadata(&resolved.join("go.mod"))?.is_some() { physical(&resolved)?; roots.push(resolved); }
        }
        Ok(roots)
    }
}

/// 📏️ Caps native directory, module and source-header observation for one overlay.
pub struct Limits {
    pub entries:usize,
    pub modules:usize,
    pub header:usize,
    pub headers:usize,
    pub path_units:usize,
}

/// 🗂️ Resolves canonical module overlays and removes physical paths superseded by their virtual input.
pub fn inventory(root:&Path,paths:Vec<String>,layout:&Value,limits:Limits,stopped:&dyn Fn()->bool)->Result<(Vec<String>,Value),i32> {
    if stopped() { return Err(CANCELLED); }
    let layout=parse_layout(layout)?;
    let mut scan=Scan{root,layout,entries:limits.entries,header_limit:limits.header,header_bytes:limits.headers,
        path_limit:limits.path_units,map:BTreeMap::new(),stopped};
    let mut primary=HashSet::new();
    for path in &paths {
        if (stopped)() { return Err(CANCELLED); }
        if path.rsplit('/').next()==Some("go.mod") { primary.insert(super::super::directory(path).to_owned()); }
    }
    let mut pending:Vec<_>=primary.iter().map(|directory|root.join(directory)).collect();
    let mut visited=HashSet::new();
    while let Some(module)=pending.pop() {
        if (stopped)() { return Err(CANCELLED); }
        let relative=inside(&module,root).ok_or_else(unavailable)?;
        if !visited.insert(module.clone()) { continue; }
        if visited.len()>limits.modules { return Err(unavailable()); }
        physical(&module)?;
        scan.module(&module,primary.contains(relative.as_str()))?;
        pending.extend(scan.replacement_modules(&module)?);
    }
    let targets:HashSet<_>=scan.map.values().map(|path|path.as_str()).collect();
    let mut result=Vec::new();
    for path in paths {
        if (stopped)() { return Err(CANCELLED); }
        if targets.contains(path.as_str()) { continue; }
        if path.ends_with(".go") {
            let mut owner=super::super::directory(&path);
            while !owner.is_empty() && !primary.contains(owner) { owner=super::super::directory(owner); }
            let local=path.strip_prefix(owner).unwrap_or(&path);
            let excluded=super::super::directory(local).split('/').any(|part|part==scan.layout.tests_directory ||
                scan.layout.opaque_directory_names.contains(part) || scan.layout.source_directory_names.contains(part));
            if excluded { continue; }
        }
        result.push(path);
    }
    result.extend(scan.map.keys().cloned());
    let rows:Vec<_>=scan.map.into_iter().collect();
    Ok((result,json!(rows)))
}
