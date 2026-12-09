//! 📋️ Classifies captured producer observations against the exact compiled inferrer protocol.

use super::{HeadError, JsonBufferBounds, JsonValue, parse_bounded_buffer};
use semio_framework_hash::sha256_hex;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

const SOURCE: &str = include_str!("../../📥️inference/🔖️stamps/🧬️schema/🔣️.json");

struct Group {
    id: String,
    path: String,
    stamp: String,
    sources: Vec<String>,
    derived: bool,
}

struct Law {
    digest: String,
    ignored: Vec<String>,
    groups: Vec<Group>,
    derived_count: usize,
}

fn strings(value: &JsonValue) -> Vec<String> {
    value.as_array().expect("inference protocol array").iter()
        .map(|value|value.as_str().expect("inference protocol string").to_owned()).collect()
}

static LAW: LazyLock<Law> = LazyLock::new(|| {
    let source=parse_bounded_buffer(SOURCE,JsonBufferBounds::for_bytes(SOURCE.len()),&||false)
        .expect("inference protocol schema");
    let protocol=&source["definitions"]["Protocol"]["const"];
    let derived=strings(&protocol["derived"]);
    let mut fragments=BTreeSet::new();
    let ignored=strings(&protocol["none"]);
    for fragment in &ignored { assert!(!fragment.is_empty()&&fragments.insert(fragment.clone())); }
    let groups=protocol["inferrers"].as_object().expect("inference protocol groups").iter().map(|(id,value)|{
        let sources=strings(&value["sources"]);
        for source in &sources { assert!(!source.is_empty()&&fragments.insert(source.clone())); }
        Group {
            id:id.to_owned(),path:format!("inferrer:{id}"),stamp:value["stamp"].as_str().expect("inference protocol stamp").into(),
            sources,derived:derived.iter().any(|name|name==id),
        }
    }).collect::<Vec<_>>();
    assert_eq!(groups.iter().filter(|group|group.derived).count(),derived.len());
    Law{digest:sha256_hex(SOURCE.as_bytes()),ignored,groups,derived_count:derived.len()}
});

fn pair(value: &JsonValue) -> Result<[&JsonValue;2],HeadError> {
    let [first,second]=value.as_array().ok_or(HeadError::Corrupt)?.as_slice() else { return Err(HeadError::Corrupt); };
    Ok([first,second])
}

fn hex(value: &str,width: usize) -> bool {
    value.len()==width&&value.bytes().all(|byte| matches!(byte,b'0'..=b'9'|b'a'..=b'f'))
}

fn fact(kind: &str,path: &str,value: &str) -> JsonValue {
    JsonValue::Array(vec![kind.into(),path.into(),value.into()])
}

pub(super) fn project(input: &JsonValue,cancelled: &dyn Fn()->bool) -> Result<JsonValue,HeadError> {
    if input["schemaSha256"].as_str()!=Some(&LAW.digest) { return Err(crate::unsupported("classification-schema")); }
    let mut derived=BTreeMap::new();
    for row in input["derived"].as_array().ok_or(HeadError::Corrupt)? {
        if cancelled() { return Err(HeadError::Cancelled); }
        let [id,value]=pair(row)?;
        let id=id.as_str().ok_or(HeadError::Corrupt)?;
        let group=LAW.groups.iter().find(|group|group.derived&&group.id==id).ok_or(HeadError::Corrupt)?;
        let stamp=if value.is_null(){None}else{
            let stamp=value.as_str().ok_or(HeadError::Corrupt)?;
            let suffix=stamp.strip_prefix(&group.stamp).and_then(|value|value.strip_prefix('+')).ok_or(HeadError::Corrupt)?;
            if !hex(suffix,32) { return Err(HeadError::Corrupt); }
            Some(stamp)
        };
        if derived.insert(id,stamp).is_some() { return Err(HeadError::Corrupt); }
    }
    if derived.len()!=LAW.derived_count { return Err(HeadError::Corrupt); }
    let active=LAW.groups.iter().filter_map(|group| {
        let stamp=if group.derived { derived.get(group.id.as_str()).copied().flatten() } else { Some(group.stamp.as_str()) };
        stamp.map(|stamp|(group,stamp))
    }).collect::<Vec<_>>();
    let sources=input["sources"].as_array().ok_or(HeadError::Corrupt)?;
    let mut facts=Vec::with_capacity(sources.len()+active.len());
    for row in sources {
        if cancelled() { return Err(HeadError::Cancelled); }
        let [path,digest]=pair(row)?.map(JsonValue::as_str);
        let (path,digest)=(path.ok_or(HeadError::Corrupt)?,digest.ok_or(HeadError::Corrupt)?);
        if path.is_empty()||path.starts_with('/')||path.contains(['\\','\0'])||path.split('/').any(|part| matches!(part,""|"."|".."))||!hex(digest,64) {
            return Err(HeadError::Corrupt);
        }
        let is_covered=|fragment:&String|path.contains(fragment.as_str());
        if !LAW.ignored.iter().any(is_covered)&&!active.iter().any(|(group,_)|group.sources.iter().any(is_covered)) {
            facts.push(fact("digest",path,digest));
        }
    }
    for (group,stamp) in active { facts.push(fact("stamp",&group.path,stamp)); }
    if cancelled() { return Err(HeadError::Cancelled); }
    Ok(JsonValue::Array(facts))
}

#[cfg(test)]
#[path = "🧪️tests/classification.rs"]
mod tests;
