//! 📤️ Evaluates narrow output boundaries against declared inputs, outputs, and streamed source paths.

use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::{HashMap, HashSet}, io::{self, BufRead, Read}, sync::Arc};

type Text = Arc<str>;
type Shape = Arc<[Text]>;
type Item = (usize, usize);

#[derive(Deserialize)]
pub(super) struct Table { text: Vec<String>, shapes: Vec<Vec<usize>>, tasks: Vec<Observed> }

#[derive(Deserialize)]
struct Observed { id: usize, name: usize, manifest: usize, positive: Vec<usize>, negative: Vec<usize>, outputs: Vec<ObservedOutput> }

#[derive(Deserialize)]
struct ObservedOutput { shape: usize, hidden: bool }

struct Observation {
    id: Text,
    name: Text,
    manifest: Text,
    positive: Vec<Shape>,
    negative: Vec<Shape>,
    outputs: Vec<Output>,
}

struct Output { shape: Shape, hidden: bool }

fn index<T: Clone>(values: &[T], at: usize) -> io::Result<T> {
    values.get(at).cloned().ok_or_else(|| io::Error::other("preflight output observation index is outside its table"))
}

impl Table {
    fn resolve(self, check: &dyn Fn() -> io::Result<()>) -> io::Result<Vec<Observation>> {
        let text = self.text.into_iter().map(Text::from).collect::<Vec<_>>();
        let shapes = self.shapes.into_iter().map(|shape| {
            check()?;
            shape.into_iter().map(|at| index(&text,at)).collect::<io::Result<Shape>>()
        }).collect::<io::Result<Vec<_>>>()?;
        self.tasks.into_iter().map(|task| {
            check()?;
            let lookup = |slots: Vec<usize>| slots.into_iter().map(|at| index(&shapes,at)).collect::<io::Result<Vec<_>>>();
            let outputs = task.outputs.into_iter().map(|row| Ok(Output {shape:index(&shapes,row.shape)?,hidden:row.hidden})).collect::<io::Result<Vec<_>>>()?;
            Ok(Observation {id:index(&text,task.id)?,name:index(&text,task.name)?,manifest:index(&text,task.manifest)?,positive:lookup(task.positive)?,negative:lookup(task.negative)?,outputs})
        }).collect()
    }
}

#[derive(Default)]
struct Node { children: HashMap<Text, usize>, order: Vec<usize>, items: Vec<Item> }

struct Trie(Vec<Node>);

fn wild(segment: &str) -> bool { segment.contains(['*', '?']) }

fn literal(shape: &[Text]) -> &[Text] {
    &shape[..shape.iter().position(|segment| wild(segment)).unwrap_or(shape.len())]
}

impl Trie {
    fn new() -> Self { Self(vec![Node::default()]) }

    fn insert(&mut self, shape: &Shape, item: Item) {
        let mut current = 0;
        for segment in literal(shape) {
            current = if let Some(&next) = self.0[current].children.get(segment) { next } else {
                let next = self.0.len();
                self.0.push(Node::default());
                self.0[current].children.insert(segment.clone(), next);
                self.0[current].order.push(next);
                next
            };
        }
        self.0[current].items.push(item);
    }

    fn candidates(&self, shape: &Shape) -> Vec<Item> {
        let mut current = 0;
        let mut result = self.0[0].items.clone();
        for segment in literal(shape) {
            let Some(&next) = self.0[current].children.get(segment) else { return result; };
            current = next;
            result.extend(&self.0[current].items);
        }
        let mut descendants = self.0[current].order.clone();
        while let Some(next) = descendants.pop() {
            result.extend(&self.0[next].items);
            descendants.extend(&self.0[next].order);
        }
        result
    }
}

fn intersection<T>(a: &[T], b: &[T], star: impl Fn(&T) -> bool, compatible: impl Fn(&T,&T) -> io::Result<bool>, check: &dyn Fn() -> io::Result<()>) -> io::Result<bool> {
    let mut pending = vec![(0, 0)];
    let mut seen = HashSet::new();
    while let Some((i, j)) = pending.pop() {
        check()?;
        if !seen.insert((i,j)) { continue; }
        match (a.get(i), b.get(j)) {
            (None, None) => return Ok(true),
            (Some(x), _) if star(x) => {
                if j<b.len() { pending.push((i,j+1)); }
                pending.push((i+1,j));
            }
            (_, Some(y)) if star(y) => {
                if i<a.len() { pending.push((i+1,j)); }
                pending.push((i,j+1));
            }
            (Some(x), Some(y)) if compatible(x,y)? => pending.push((i+1,j+1)),
            _ => (),
        }
    }
    Ok(false)
}

fn globs(a: &[Text], b: &[Text], check: &dyn Fn() -> io::Result<()>) -> io::Result<bool> {
    let compatible = |x: &Text, y: &Text| {
        if !wild(x) && !wild(y) { return Ok(x==y); }
        let one = x.encode_utf16().collect::<Vec<_>>();
        let two = y.encode_utf16().collect::<Vec<_>>();
        intersection(&one,&two,|c| *c==42,|x,y| Ok(x==y||*x==63||*y==63),check)
    };
    intersection(a,b,|part| part.as_ref()=="**",compatible,check)
}

fn source_matches(tasks: &[Observation], source: &mut dyn BufRead, maximum: u64, maximum_path: u64, check: &dyn Fn() -> io::Result<()>) -> io::Result<HashSet<Item>> {
    let mut candidates = Trie::new();
    for (task, observation) in tasks.iter().enumerate() {
        for (index, output) in observation.outputs.iter().enumerate() {
            if !output.hidden && literal(&output.shape).len() != output.shape.len() { candidates.insert(&output.shape,(task,index)); }
        }
    }
    let mut seen = HashSet::new();
    let mut buffer = Vec::new();
    let mut consumed = 0_u64;
    loop {
        check()?;
        buffer.clear();
        let count = source.take(maximum_path + 1).read_until(0,&mut buffer)? as u64;
        if count == 0 { break; }
        consumed += count;
        if consumed>maximum || count>maximum_path || buffer.pop()!=Some(0) || buffer.is_empty() {
            return Err(io::Error::other("bounded terminated preflight source path required"));
        }
        let path = std::str::from_utf8(&buffer).map_err(io::Error::other)?;
        let parts = path.split('/').collect::<Vec<_>>();
        let mut current = 0;
        for (depth, part) in parts.iter().enumerate() {
            for &(task,index) in &candidates.0[current].items {
                if current==0 && path<"/" || seen.contains(&(task,index)) { continue; }
                let shape = &tasks[task].outputs[index].shape;
                let segments = parts.iter().map(|part| Text::from(*part)).collect::<Vec<_>>();
                if globs(shape,&segments,check)? { seen.insert((task,index)); }
            }
            if depth+1 == parts.len() { break; }
            let Some(&next) = candidates.0[current].children.get(*part) else { break; };
            current = next;
        }
    }
    Ok(seen)
}

fn declaration(task: &Observation, field: &str) -> Value {
    json!({"file":task.manifest.as_ref(),"key":format!("targets.{}.{field}",task.name)})
}

fn finding(task: &Observation, code: &str, path: &str, secondary: Option<(&Observation,&str)>) -> Value {
    let mut row = json!({"law":"outputs","code":code,"severity":if code=="output-feeds-own-input" {"warning"} else {"error"},
                        "subject":task.id.as_ref(),"path":path,"declarations":[declaration(task,"outputs")]});
    if let Some((other,field)) = secondary {
        if other.id!=task.id { row["other"] = json!(other.id.as_ref()); }
        row["declarations"].as_array_mut().expect("output declarations").push(declaration(other,field));
    }
    row
}

pub(super) fn evaluate(table: Table, source: &mut dyn BufRead, maximum: u64, maximum_path: u64, maximum_reply: usize, check: &dyn Fn() -> io::Result<()>) -> io::Result<Vec<Value>> {
    let tasks = table.resolve(check)?;
    let by_id = |a: usize, b: usize| tasks[a].id.encode_utf16().cmp(tasks[b].id.encode_utf16());
    let mut order = (0..tasks.len()).collect::<Vec<_>>();
    order.sort_unstable_by(|&a,&b| by_id(a,b));
    if order.windows(2).any(|pair| by_id(pair[0],pair[1]).is_eq()) { return Err(io::Error::other("unique preflight output task identifiers required")); }
    let mut inputs = Trie::new();
    let mut outputs = Trie::new();
    for (index, task) in tasks.iter().enumerate() {
        check()?;
        for (at, shape) in task.positive.iter().enumerate() { inputs.insert(shape,(index,at)); }
        for (at, output) in task.outputs.iter().enumerate() { outputs.insert(&output.shape,(index,at)); }
    }
    let source_matches = source_matches(&tasks,source,maximum,maximum_path,check)?;
    let mut findings = Vec::new();
    let mut reply_bytes = r#"{"version":1,"phase":"outputs","result":[]}"#.len()+1;
    let mut report = |finding: Value| {
        reply_bytes += finding.to_string().len() + usize::from(!findings.is_empty());
        if reply_bytes>maximum_reply { return Err(io::Error::other("bounded preflight source finding reply required")); }
        findings.push(finding);
        Ok(())
    };
    for index in order {
        check()?;
        let task = &tasks[index];
        let (mut overlaps,mut wraps,mut feeds,mut parents) = (HashSet::new(),HashSet::new(),HashSet::new(),HashSet::new());
        for (at, output) in task.outputs.iter().enumerate() {
            let shape = &output.shape;
            let path = shape.join("/");
            for (other,other_at) in outputs.candidates(shape) {
                check()?;
                if by_id(other,index).is_gt() && !overlaps.contains(&other) && globs(shape,&tasks[other].outputs[other_at].shape,check)? {
                    overlaps.insert(other);
                    report(finding(task,"output-overlaps-output",&path,Some((&tasks[other],"outputs"))))?;
                }
            }
            if output.hidden { continue; }
            if let Some((_,inner)) = shape.split_last().filter(|(last,inner)| last.as_ref()=="**" && !inner.iter().any(|part| wild(part))) {
                for (other,other_at) in inputs.candidates(shape) {
                    check()?;
                    if other!=index && literal(&tasks[other].positive[other_at]).starts_with(inner) && wraps.insert(other) {
                        report(finding(task,"output-wraps-inputs",&path,Some((&tasks[other],"inputs"))))?;
                    }
                }
            }
            if !feeds.contains(&path) && matches_any(shape,&task.positive,check)? {
                let sample = shape.iter().map(|part| if part.as_ref()=="**" { Text::from("x") } else { Text::from(part.replace(['*','?'],"x")) }).collect::<Shape>();
                if !matches_any(&sample,&task.negative,check)? {
                    report(finding(task,"output-feeds-own-input",&path,Some((task,"inputs"))))?;
                    feeds.insert(path.clone());
                }
            }
            if source_matches.contains(&(index,at)) && parents.insert(path.clone()) {
                report(finding(task,"output-parent-of-source",&path,None))?;
            }
        }
    }
    Ok(findings)
}

fn matches_any(shape: &Shape, others: &[Shape], check: &dyn Fn() -> io::Result<()>) -> io::Result<bool> {
    for other in others { if globs(shape,other,check)? { return Ok(true); } }
    Ok(false)
}
