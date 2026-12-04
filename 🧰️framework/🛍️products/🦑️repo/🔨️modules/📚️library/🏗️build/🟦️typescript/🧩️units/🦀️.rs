//! 🧩️ Projects resolved TypeScript and JavaScript files into deterministic declaration units.

use semio_framework_repo_workspace::Pattern;
use serde::{Deserialize, Serialize};
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet};
use std::sync::LazyLock;

use super::{directory, graph::components, unavailable, CANCELLED};

static POLICY: LazyLock<Policy> = LazyLock::new(|| serde_json::from_str(include_str!("🔣️.json")).expect("TypeScript unit policy"));

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Policy { seeds: Seeds, cycles: Cycles, coarsen: Coarsen }
#[derive(Deserialize)]
struct Seeds { markers: Vec<String>, manifests: bool, roots: Vec<String>, isolate: Vec<String>, ambient: Vec<String> }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cycles { collapse_files: usize, refine_rounds: usize }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Coarsen { minimum_files: usize }

/// 📥️ The source relationships reported by the compiler's configuration and module resolution owner.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inputs {
    pub files: Vec<String>,
    pub manifests: Vec<String>,
    pub edges: Vec<[usize; 2]>,
    pub json_files: Vec<String>,
    pub json: Vec<[usize; 2]>,
}

/// 📦️ The files, JSON inputs, and declaration dependencies of a single check unit.
#[derive(Serialize)]
pub struct Unit {
    id: String,
    label: String,
    files: Vec<String>,
    json: Vec<String>,
    dependencies: Vec<String>,
    leaf: bool,
}

#[derive(Serialize)]
struct Component { unit: String, members: usize, files: usize }

/// 📝️ The ordered check plan body used by the existing digest and publication authority.
#[derive(Serialize)]
pub struct Plan {
    version: u8,
    family: String,
    units: Vec<Unit>,
    ambient: Vec<String>,
    manifests: Vec<String>,
    order: Vec<String>,
    components: Vec<Component>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Dir, SelfFiles, File, Group }

struct Spec { id: String, kind: Kind, prefix: String, isolate: Option<String> }

#[derive(Default)]
struct Units { specs: Vec<Spec>, ids: HashMap<String, usize> }

impl Units {
    fn add(&mut self, kind: Kind, prefix: String, isolate: Option<String>) -> usize {
        let name = match kind { Kind::Dir => "dir", Kind::SelfFiles => "self", Kind::File => "file", Kind::Group => "group" };
        let mut id = format!("{name}:{prefix}");
        if let Some(name) = &isolate { id.push('#'); id.push_str(name); }
        if let Some(&known) = self.ids.get(&id) { return known; }
        let index = self.specs.len();
        self.ids.insert(id.clone(), index);
        self.specs.push(Spec { id, kind, prefix, isolate });
        index
    }

    fn sort(&self, ids: &mut [usize]) { ids.sort_unstable_by(|&a, &b| utf16(&self.specs[a].id, &self.specs[b].id)); }

    fn group(&mut self, members: &[usize], cluster: bool) -> usize {
        let id = &self.specs[members[0]].id;
        let prefix = id.split_once(':').unwrap().1;
        self.add(Kind::Group, if cluster { format!("cluster/{prefix}") } else { prefix.to_owned() }, None)
    }
}

struct Graph { members: Vec<Vec<usize>>, out: Vec<BTreeSet<usize>>, incoming: Vec<BTreeSet<usize>> }
impl Graph {
    fn build(assign: &[usize], edges: &[[usize; 2]], units: usize, cancelled: &dyn Fn() -> bool) -> Result<Self, i32> {
        let mut result = Self { members: vec![Vec::new(); units], out: vec![BTreeSet::new(); units], incoming: vec![BTreeSet::new(); units] };
        for (file, &unit) in assign.iter().enumerate() {
            check(cancelled)?;
            result.members[unit].push(file);
        }
        for &[from, to] in edges {
            check(cancelled)?;
            let (a, b) = (assign[from], assign[to]);
            if a != b { result.out[a].insert(b); result.incoming[b].insert(a); }
        }
        Ok(result)
    }

    fn merge(&mut self, target: usize, cluster: &[usize], assign: &mut [usize]) {
        if self.members.len() <= target {
            self.members.resize_with(target + 1, Vec::new);
            self.out.resize_with(target + 1, BTreeSet::new);
            self.incoming.resize_with(target + 1, BTreeSet::new);
        }
        let mut files = Vec::new();
        let (mut outgoing, mut incoming) = (BTreeSet::new(), BTreeSet::new());
        for &unit in cluster {
            files.append(&mut self.members[unit]);
            outgoing.append(&mut self.out[unit]);
            incoming.append(&mut self.incoming[unit]);
        }
        for &unit in cluster { outgoing.remove(&unit); incoming.remove(&unit); }
        for &unit in &outgoing {
            for id in cluster { self.incoming[unit].remove(id); }
            self.incoming[unit].insert(target);
        }
        for &unit in &incoming {
            for id in cluster { self.out[unit].remove(id); }
            self.out[unit].insert(target);
        }
        for &file in &files { assign[file] = target; }
        self.members[target] = files;
        self.out[target] = outgoing;
        self.incoming[target] = incoming;
    }
}

fn utf16(a: &str, b: &str) -> Ordering { a.encode_utf16().cmp(b.encode_utf16()) }
fn check(cancelled: &dyn Fn() -> bool) -> Result<(), i32> { if cancelled() { Err(CANCELLED) } else { Ok(()) } }
fn relative_to<'a>(file: &'a str, root: &str) -> &'a str { if root.is_empty() {file} else {&file[root.len() + 1..]} }

fn stem(file: &str) -> Option<&str> {
    if file.ends_with(".d.ts") { return None; }
    file.strip_suffix(".ts").or_else(||file.strip_suffix(".tsx"))
}

fn collisions<'a>(paths: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = HashSet::new();
    paths.filter_map(stem).any(|stem| !seen.insert(stem))
}

fn roots<'a>(files: &'a [String], manifests: &'a [String], seeds: &Seeds, cancelled: &dyn Fn() -> bool) -> Result<HashSet<&'a str>, i32> {
    let markers = seeds.markers.iter().map(String::as_str).collect::<HashSet<_>>();
    let globs = seeds.roots.iter().map(|rule|rule.split('/').collect::<Vec<_>>()).collect::<Vec<_>>();
    let mut result = HashSet::from([""]);
    if seeds.manifests {
        result.extend(manifests.iter().map(String::as_str).filter(|path| !path.split('/').any(|name|markers.contains(name))));
    }
    let mut seen = HashSet::new();
    for file in files {
        check(cancelled)?;
        let mut path = directory(file);
        while !path.is_empty() && seen.insert(path) {
            let parent = directory(path);
            if markers.contains(path.rsplit('/').next().unwrap()) { result.insert(parent); }
            if globs.iter().any(|rule| {
                let mut segments = path.split('/');
                rule.iter().all(|part|segments.next().is_some_and(|segment|*part == "*" || *part == segment)) && segments.next().is_none()
            }) { result.insert(path); }
            path = parent;
        }
    }
    Ok(result)
}

fn patterns(names: &[String]) -> Result<Vec<Pattern>, i32> {
    names.iter().map(|name|{
        if name.split('/').any(|part|part.contains("**") && part != "**") { return Err(unavailable()); }
        let mut escaped=String::new();
        for ch in name.chars() {
            if matches!(ch,'?'|'['|'\\') { escaped.push('\\'); }
            escaped.push(ch);
        }
        Pattern::compile_replica_ignore(&escaped).ok_or_else(unavailable)
    }).collect()
}

fn reach(starts: &[usize], edges: &[BTreeSet<usize>], cancelled: &dyn Fn() -> bool) -> Result<HashSet<usize>,i32> {
    let mut seen=starts.iter().copied().collect::<HashSet<_>>();
    let mut stack=starts.to_vec();
    while let Some(node)=stack.pop() {
        check(cancelled)?;
        for &next in &edges[node] { if seen.insert(next) { stack.push(next); } }
    }
    Ok(seen)
}

fn coarsen(files:&[String],units:&mut Units,assign:&mut [usize],mut graph:Graph,minimum:usize,cancelled:&dyn Fn()->bool) -> Result<(),i32> {
    if minimum<2 { return Ok(()); }
    let mut buckets: HashMap<String,Vec<usize>>=HashMap::new();
    for (id,members) in graph.members.iter().enumerate() {
        check(cancelled)?;
        let spec=&units.specs[id];
        if members.is_empty() || members.len()>=minimum || spec.kind==Kind::Group { continue; }
        let label=format!("{}|{}|",directory(&spec.prefix),spec.isolate.as_deref().unwrap_or(""));
        buckets.entry(label).or_default().push(id);
    }
    let mut buckets=buckets.into_iter().collect::<Vec<_>>();
    buckets.sort_unstable_by(|a,b|utf16(&a.0,&b.0));
    for (_,mut candidates) in buckets {
        units.sort(&mut candidates);
        let mut cluster=Vec::new();
        let mut size=0;
        for candidate in candidates {
            check(cancelled)?;
            if graph.members[candidate].is_empty() { continue; }
            cluster.push(candidate);
            let mut down=reach(&cluster,&graph.out,cancelled)?;
            for node in &cluster { down.remove(node); }
            let up=reach(&cluster,&graph.incoming,cancelled)?;
            if down.iter().any(|node|up.contains(node)) || collisions(cluster.iter().flat_map(|&node|graph.members[node].iter().map(|&file|files[file].as_str()))) {
                cluster.pop();
                continue;
            }
            size+=graph.members[candidate].len();
            if size>=minimum {
                if cluster.len()>1 { graph.merge(units.group(&cluster,true),&cluster,assign); }
                cluster.clear();
                size=0;
            }
        }
        if cluster.len()>1 { graph.merge(units.group(&cluster,true),&cluster,assign); }
    }
    Ok(())
}

fn refine(files:&[String],units:&mut Units,assign:&mut [usize],edges:&[[usize;2]],policy:&Cycles,cancelled:&dyn Fn()->bool) -> Result<Graph,i32> {
    let mut frozen=HashSet::new();
    for round in 1.. {
        let graph=Graph::build(assign,edges,units.specs.len(),cancelled)?;
        let mut cyclic=components(&graph.out,cancelled)?.into_iter().filter(|component|component.len()>1).collect::<Vec<_>>();
        if cyclic.is_empty() { return Ok(graph); }
        for component in &mut cyclic { units.sort(component); }
        for component in cyclic {
            check(cancelled)?;
            let component_files=component.iter().flat_map(|&id|graph.members[id].iter().map(|&file|files[file].as_str()));
            let count=component_files.clone().count();
            let clash=collisions(component_files);
            let splittable=|id:usize,units:&Units,frozen:&HashSet<usize>| {
                let kind=units.specs[id].kind;
                graph.members[id].len()>1 && !matches!(kind,Kind::File|Kind::Group) && (clash || kind!=Kind::SelfFiles && !frozen.contains(&id))
            };
            let divisible=component.iter().any(|&id|splittable(id,units,&frozen));
            if !divisible || (!clash && (count<=policy.collapse_files || round>policy.refine_rounds)) {
                let group=units.group(&component,false);
                for id in component { for &file in &graph.members[id] { assign[file]=group; } }
                frozen.insert(group);
                continue;
            }
            for id in component {
                if !splittable(id,units,&frozen) { frozen.insert(id); continue; }
                let spec=&units.specs[id];
                let (kind,prefix,isolate)=(spec.kind,spec.prefix.clone(),spec.isolate.clone());
                for &file in &graph.members[id] {
                    check(cancelled)?;
                    assign[file]=if kind==Kind::SelfFiles { units.add(Kind::File,files[file].clone(),None) }
                    else if let Some((segment,_))=relative_to(&files[file],&prefix).split_once('/') {
                        let child=if prefix.is_empty() { segment.to_owned() } else { format!("{prefix}/{segment}") };
                        units.add(Kind::Dir,child,isolate.clone())
                    } else { units.add(Kind::SelfFiles,prefix.clone(),isolate.clone()) };
                }
            }
        }
    }
    unreachable!()
}

/// 🧮️ Plans an already resolved program with the repository's authored TypeScript unit rules.
pub fn plan(inputs:Inputs,family:String,cancelled:&dyn Fn()->bool)->Result<Plan,i32> { project(inputs,family,&POLICY,cancelled) }

fn project(inputs:Inputs,family:String,policy:&Policy,cancelled:&dyn Fn()->bool)->Result<Plan,i32> {
    let Inputs {files,mut manifests,edges,json_files,json}=inputs;
    let patterns=patterns(&policy.seeds.ambient)?;
    let mut indices=vec![None;files.len()];
    let (mut selected,mut ambient)=(Vec::new(),Vec::new());
    for (index,file) in files.into_iter().enumerate() {
        check(cancelled)?;
        if patterns.iter().any(|pattern|pattern.matches(&file)) { ambient.push(file); }
        else { selected.push((index,file)); }
    }
    selected.sort_unstable_by(|a,b|utf16(&a.1,&b.1));
    let files=selected.into_iter().enumerate().map(|(index,(original,file))|{
        indices[original]=Some(index);
        file
    }).collect::<Vec<_>>();
    ambient.sort_unstable_by(|a,b|utf16(a,b));
    manifests.sort_unstable_by(|a,b|utf16(a,b));
    let roots=roots(&files,&manifests,&policy.seeds,cancelled)?;
    let mut units=Units::default();
    let mut assign=Vec::with_capacity(files.len());
    let isolate=policy.seeds.isolate.iter().map(String::as_str).collect::<HashSet<_>>();
    let mut stems=HashMap::<(usize,&str),Vec<usize>>::new();
    for (index,file) in files.iter().enumerate() {
        check(cancelled)?;
        let mut root=directory(file);
        while !roots.contains(root) { root=directory(root); }
        let name=directory(relative_to(file,root)).split('/').find(|name|isolate.contains(name));
        let id=units.add(Kind::Dir,root.to_owned(),name.map(str::to_owned));
        assign.push(id);
        if let Some(stem)=stem(file) { stems.entry((id,stem)).or_default().push(index); }
    }
    for group in stems.values().filter(|group|group.len()>1) {
        for &index in group.iter().filter(|&&index|files[index].ends_with(".tsx")) {
            assign[index]=units.add(Kind::File,files[index].clone(),None);
        }
    }
    let mut in_scope=Vec::new();
    for [from,to] in edges {
        check(cancelled)?;
        let a=indices.get(from).ok_or_else(unavailable)?;
        let b=indices.get(to).ok_or_else(unavailable)?;
        if let (Some(a),Some(b))=(*a,*b) { if a!=b { in_scope.push([a,b]); } }
    }
    let edges=in_scope;
    let graph=refine(&files,&mut units,&mut assign,&edges,&policy.cycles,cancelled)?;
    coarsen(&files,&mut units,&mut assign,graph,policy.coarsen.minimum_files,cancelled)?;
    let graph=Graph::build(&assign,&edges,units.specs.len(),cancelled)?;
    let mut ids=graph.members.iter().enumerate().filter_map(|(id,files)|(!files.is_empty()).then_some(id)).collect::<Vec<_>>();
    units.sort(&mut ids);
    let mut ranks=vec![0;units.specs.len()];
    let mut json_by_unit=vec![HashSet::new();units.specs.len()];
    for (rank,&id) in ids.iter().enumerate() { ranks[id]=rank; }
    for [from,to] in json {
        check(cancelled)?;
        let file=indices.get(from).ok_or_else(unavailable)?;
        let target=json_files.get(to).ok_or_else(unavailable)?;
        if let Some(file)=file { json_by_unit[assign[*file]].insert(target.as_str()); }
    }
    let mut pending=graph.out.iter().map(BTreeSet::len).collect::<Vec<_>>();
    let mut ready=ids.iter().copied().filter(|&id|pending[id]==0).map(|id|Reverse(ranks[id])).collect::<BinaryHeap<_>>();
    let mut order=Vec::new();
    while let Some(Reverse(rank))=ready.pop() {
        check(cancelled)?;
        let id=ids[rank];
        order.push(units.specs[id].id.clone());
        for &dependent in &graph.incoming[id] {
            pending[dependent]-=1;
            if pending[dependent]==0 { ready.push(Reverse(ranks[dependent])); }
        }
    }
    if order.len()!=ids.len() { return Err(unavailable()); }
    let mut planned=Vec::new();
    let mut components=Vec::new();
    for id in ids {
        check(cancelled)?;
        let spec=&units.specs[id];
        let mut json=std::mem::take(&mut json_by_unit[id]).into_iter().collect::<Vec<_>>();
        json.sort_unstable_by(|a,b|utf16(a,b));
        let mut deps=graph.out[id].iter().copied().collect::<Vec<_>>();
        deps.sort_unstable_by_key(|&id|ranks[id]);
        let files=graph.members[id].iter().map(|&file|files[file].clone()).collect::<Vec<_>>();
        if spec.kind==Kind::Group { components.push(Component {unit:spec.id.clone(),members:0,files:files.len()}); }
        planned.push(Unit {id:spec.id.clone(),label:if spec.prefix.is_empty(){".".to_owned()}else{spec.prefix.clone()},files,json:json.into_iter().map(str::to_owned).collect(),dependencies:deps.into_iter().map(|id|units.specs[id].id.clone()).collect(),leaf:graph.incoming[id].is_empty()});
    }
    let manifests=manifests.into_iter().map(|directory|if directory.is_empty(){"package.json".to_owned()}else{format!("{directory}/package.json")}).collect();
    Ok(Plan {version:1,family,units:planned,ambient,manifests,order,components})
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn neutral_programs_keep_units_ambient_and_dependency_order() {
        let fixture:Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let mut authored=fixture["document"].clone();
            if let Some(overrides)=row["override"].as_object() {
                for (field,values) in overrides {
                    for (key,value) in values.as_object().unwrap() { authored[field][key]=value.clone(); }
                }
            }
            let policy=serde_json::from_value(authored).unwrap();
            let files: Vec<String>=serde_json::from_value(row["files"].clone()).unwrap();
            let manifests=serde_json::from_value(row["manifests"].clone()).unwrap();
            let ids=files.iter().enumerate().map(|(index,file)|(file.as_str(),index)).collect::<HashMap<_,_>>();
            let edges=row["edges"].as_array().unwrap().iter().filter_map(|edge|Some([*ids.get(edge[0].as_str()?)?,*ids.get(edge[1].as_str()?)?])).collect();
            let mut json_files=Vec::new();
            let json=row["json"].as_array().unwrap().iter().filter_map(|edge|{
                let from=*ids.get(edge[0].as_str()?)?;
                let to=json_files.len();
                json_files.push(edge[1].as_str()?.to_owned());
                Some([from,to])
            }).collect();
            let inputs=Inputs {files,manifests,edges,json_files,json};
            let plan=project(inputs,"tsconfig.json".into(),&policy,&||false).map_err(|status|(status,&row["name"])).unwrap();
            let mut shape=serde_json::Map::new();
            for unit in plan.units { shape.insert(unit.id,json!({"files":unit.files,"json":unit.json,"dependencies":unit.dependencies})); }
            let mut expected=row["expect"]["units"].clone();
            for unit in expected.as_object_mut().unwrap().values_mut() {
                unit["files"].as_array_mut().unwrap().sort_by(|a,b|utf16(a.as_str().unwrap(),b.as_str().unwrap()));
            }
            assert_eq!(json!(shape),expected,"{}",row["name"]);
            assert_eq!(json!(plan.order),row["expect"]["order"],"{}",row["name"]);
            assert_eq!(json!(plan.ambient),row["expect"]["ambient"],"{}",row["name"]);
        }
    }
}
