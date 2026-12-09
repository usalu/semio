//! 🔖️ Reproduces retained derived conformance receipts from the physical Source.

use super::{ancestry, canonicalize, checkpoint, child, decode, directory_facts, js_index, memo,
    library_path, observation_error, ordinary_segment, string, strings, MaterialAuthority, MaterialRow,
    Physical, RegistryError, LAW};
use RegistryError::{Changed, Invalid, Missing, Unavailable};
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
use semio_framework_filesystem_workspace::{EntryFacts, IndexedRead, Workspace};
use semio_framework_hash::{hex_lower, sha256_hex, Sha256};
use semio_framework_schema_validator::{JsonValue, OwnedJsonSchemaValidator};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[path = "lexical.rs"]
mod lexical;

const BASE: &str = "🏗️build/🕸️graph/📥️inference/🔖️stamps/🧮️conformance";
const RECEIPT_SCHEMA: &str = include_str!("../../../📥️inference/🔖️stamps/🧮️conformance/🧬️schema/🔣️.json");
const PROTOCOL: &str = include_str!("../../../📥️inference/🔖️stamps/🧬️schema/🔣️.json");
const CAPTURE: &str = include_str!("../../../📥️inference/♻️revision/📋️roster/📌️capture/🔣️.json");

struct ReceiptLaw {
    corpus: OwnedJsonSchemaValidator,
    record: OwnedJsonSchemaValidator,
    probe: JsonValue,
    protocol: JsonValue,
    source_bound: u64,
    text_bound: u64,
    probes: usize,
    receipt_bound: u64,
}

static RECEIPTS: LazyLock<ReceiptLaw> = LazyLock::new(|| {
    let contract=|text:&str| decode(text,text.len(),&||false).expect("conformance source contract");
    let schema=contract(RECEIPT_SCHEMA);
    let validator=|name: &str| {
        let mut schema=schema.clone();
        schema.as_object_mut().unwrap().insert("$ref",JsonValue::from(format!("#/definitions/{name}")));
        OwnedJsonSchemaValidator::compile_value(&schema).expect("conformance document schema")
    };
    let capture=contract(CAPTURE);
    let policy=&capture["definitions"]["Policy"]["const"];
    ReceiptLaw {
        corpus: validator("Corpus"), record: validator("Record"),
        probe: schema["definitions"]["SourceProbe"]["const"].clone(),
        protocol: contract(PROTOCOL)["definitions"]["Protocol"]["const"].clone(),
        source_bound: policy["maximumSourceTextFileBytes"].as_u64().unwrap(),
        text_bound: policy["maximumSourceTextBytes"].as_u64().unwrap(),
        probes: policy["maximumSourceProbes"].as_u64().unwrap() as usize,
        receipt_bound: policy["maximumReceiptBytes"].as_u64().unwrap(),
    }
});

/// 🏷️ A locally verified stamp and the exact conformance closure key that names its receipt.
#[derive(Debug)]
pub struct DerivedStamp {
    pub id: String,
    pub key: String,
    pub stamp: Option<String>,
}

/// 🔏️ A held native Source witness for the selected current generation reader.
pub struct CurrentSourceAuthority {
    material: MaterialAuthority,
    candidates: BTreeMap<String,Member>,
    receipts: ReceiptWorkspace,
    derived: Vec<DerivedStamp>,
}

struct Member {
    facts: Option<EntryFacts>,
    digest: Option<String>,
}

struct ReceiptWorkspace {
    root: PathBuf,
    workspace: Workspace,
    ancestry: Vec<Physical>,
    observations: BTreeMap<String,EntryFacts>,
}

impl CurrentSourceAuthority {
    /// 📥️ Recomputes both derived keys from anchored producer Source and verifies their real local records.
    pub fn capture(workspace: &Path, receipts: &Path, cancelled: &dyn Fn()->bool) -> Result<Self,RegistryError> {
        let _memo=memo::Scope::open(&receipts.parent().unwrap_or(receipts).join("source-observations"),workspace);
        let material=MaterialAuthority::capture(workspace,cancelled)?;
        if material.protocol_digest()!=sha256_hex(PROTOCOL.as_bytes()) { return Err(Unavailable); }
        for (path,compiled) in [
            ("🏗️build/🕸️graph/🕰️generations/🧬️schema/🔣️.json",include_str!("../../../🕰️generations/🧬️schema/🔣️.json")),
            ("🏗️build/👁️observation/🧬️schema/🔣️.json",include_str!("../../../../👁️observation/🧬️schema/🔣️.json")),
        ] {
            let path=library_path(path)?;
            if !material.observations.get(&path).is_some_and(|source| source.digest==sha256_hex(compiled.as_bytes())) {
                return Err(Unavailable);
            }
        }
        let expected=string(&RECEIPTS.probe,"expression")?;
        if RECEIPTS.probe["revision"].as_u64()!=Some(1) || sha256_hex(expected.as_bytes())!=lexical::EXPRESSION_SHA256 {
            return Err(Unavailable);
        }
        let mut source=ConformanceScope {
            material:&material,members:BTreeMap::new(),bytes_remaining:RECEIPTS.text_bound,cancelled,
        };
        let schema=library_path(&child(BASE,"🧬️schema/🔣️.json"))?;
        if source.read(&schema,false)?.0!=sha256_hex(RECEIPT_SCHEMA.as_bytes()) { return Err(Unavailable); }
        let corpus=source.json(&library_path(&child(BASE,"🔣️.json"))?)?;
        RECEIPTS.corpus.validate_value(&corpus).map_err(|_|Invalid)?;
        let mut records=ReceiptWorkspace::open(receipts,cancelled)?;
        let mut derived=Vec::new();
        for id in strings(&RECEIPTS.protocol["derived"])? {
            checkpoint(cancelled)?;
            if !ordinary_segment(id) { return Err(Invalid); }
            let key=source.key(id,&corpus["providers"][id])?;
            let stamp=match records.stamp(id,&key,string(&RECEIPTS.protocol["inferrers"][id],"stamp")?,cancelled) {
                Ok(stamp)=>Some(stamp),
                Err(Missing)=>None,
                Err(error)=>return Err(error),
            };
            derived.push(DerivedStamp{id:id.into(),key,stamp});
        }
        let candidates=source.members;
        let hold=Self { material,candidates,receipts:records,derived };
        hold.recheck(cancelled)?;
        Ok(hold)
    }

    /// 📋️ Returns the ordered material rows of the successful physical Source.
    pub fn rows(&self) -> &[MaterialRow] { self.material.rows() }

    /// 🧬️ Returns the exact protocol digest applied by the native closure reader.
    pub fn protocol_digest(&self) -> &str { self.material.protocol_digest() }

    /// 🗝️ Returns the bound derived identities, each authenticated from its own local record.
    pub fn derived(&self) -> &[DerivedStamp] { &self.derived }

    /// 🔁️ Rejects changed materials, changed import candidates and replaced receipts before a generation is served.
    pub fn recheck(&self, cancelled: &dyn Fn()->bool) -> Result<(),RegistryError> {
        self.material.recheck(cancelled)?;
        for (path,member) in &self.candidates {
            checkpoint(cancelled)?;
            let current=self.material.workspace.entry_facts(path,cancelled).map_err(observation_error)?;
            match (&member.facts,&current) {
                (Some(left),Some(right)) if left.directory&&right.directory
                    && left.physical_identity()==right.physical_identity()&&left.native_mode()==right.native_mode()=>{},
                (left,right) if left==right=>{},
                _=>return Err(Changed),
            }
        }
        self.receipts.recheck(cancelled)?;
        self.material.check_root(cancelled)
    }
}

struct ConformanceScope<'a> {
    material: &'a MaterialAuthority,
    members: BTreeMap<String,Member>,
    bytes_remaining: u64,
    cancelled: &'a dyn Fn()->bool,
}

impl ConformanceScope<'_> {
    fn observe(&mut self, path: &str) -> Result<&mut Member,RegistryError> {
        checkpoint(self.cancelled)?;
        if !self.members.contains_key(path) {
            if self.members.len()>=RECEIPTS.probes { return Err(Unavailable); }
            let (facts,digest)=match self.material.observations.get(path) {
                Some(seen)=>(Some(seen.facts.clone()),Some(seen.digest.clone())),
                None=>(self.material.workspace.entry_facts(path,self.cancelled).map_err(observation_error)?,None),
            };
            self.members.insert(path.into(),Member{facts,digest});
        }
        self.members.get_mut(path).ok_or(Changed)
    }

    fn file(&mut self, path: &str) -> Result<bool,RegistryError> {
        Ok(self.observe(path)?.facts.as_ref().is_some_and(|facts| !facts.directory))
    }

    fn read(&mut self, path: &str, retain: bool) -> Result<(String,Option<String>),RegistryError> {
        let row=self.observe(path)?;
        if !retain {
            if let Some(digest)=&row.digest { return Ok((digest.clone(),None)); }
        }
        let facts=self.admit(path,retain)?;
        let limit=if retain { RECEIPTS.source_bound } else { LAW.max_file };
        let remembered=if retain { None } else { memo::digest(path,&facts) };
        let (digest,text)=match remembered {
            Some(digest)=>(digest,None),
            None=>read_exact(&self.material.workspace,path,&facts,limit,retain,self.cancelled)?,
        };
        if !retain { memo::remember(path,&facts,&digest,None); }
        self.bind(path,digest,text)
    }

    fn admit(&mut self, path: &str, retain: bool) -> Result<EntryFacts,RegistryError> {
        let facts=self.observe(path)?.facts.as_ref().ok_or(Missing)?.clone();
        let limit=if retain { RECEIPTS.source_bound } else { LAW.max_file };
        if facts.directory||facts.byte_length()>limit||facts.link_count()!=1 { return Err(Unavailable); }
        self.bytes_remaining=self.bytes_remaining.checked_sub(facts.byte_length()).ok_or(Unavailable)?;
        Ok(facts)
    }

    fn bind(&mut self, path: &str, digest: String, text: Option<String>) -> Result<(String,Option<String>),RegistryError> {
        let expected=&mut self.members.get_mut(path).ok_or(Changed)?.digest;
        if expected.as_ref().is_some_and(|value|value!=&digest) { return Err(Changed); }
        *expected=Some(digest.clone());
        Ok((digest,text))
    }

    fn imports(&mut self, path: &str, minimum: usize, per_byte: usize) -> Result<Vec<String>,RegistryError> {
        let facts=self.observe(path)?.facts.as_ref().ok_or(Missing)?.clone();
        if let (Some(list),Some(digest))=(memo::imports(path,&facts),memo::digest(path,&facts)) {
            if self.members.get(path).is_some_and(|row|row.digest.as_ref().is_none_or(|known|known==&digest)) {
                self.admit(path,true)?;
                self.bind(path,digest,None)?;
                return Ok(list);
            }
        }
        let (digest,text)=self.read(path,true)?;
        let list=lexical::imports(text.as_deref().ok_or(Invalid)?,minimum,per_byte,self.cancelled)?.into_iter().map(str::to_owned).collect::<Vec<_>>();
        memo::remember(path,&facts,&digest,Some(&list));
        Ok(list)
    }

    fn json(&mut self,path:&str) -> Result<JsonValue,RegistryError> {
        let (_,text)=self.read(path,true)?;
        decode(text.as_deref().ok_or(Invalid)?,RECEIPTS.source_bound as usize,self.cancelled)
    }

    fn key(&mut self,id:&str,provider:&JsonValue) -> Result<String,RegistryError> {
        let suffixes=strings(&RECEIPTS.probe["suffixes"])?;
        let policy=|name:&str| RECEIPTS.probe[name].as_u64().unwrap() as usize;
        let min=policy("minimumLexicalWork");
        let per=policy("maximumWorkPerSourceByte");
        let mut pending=strings(&provider["entries"])?.into_iter().map(library_path).collect::<Result<Vec<_>,_>>()?;
        let mut closure=BTreeSet::new();
        while let Some(file)=pending.pop() {
            checkpoint(self.cancelled)?;
            if closure.contains(&file)||!self.file(&file)? { continue; }
            if !file.ends_with(".json") {
                let names=self.imports(&file,min,per)?;
                let directory=file.rsplit_once('/').map_or("",|(directory,_)|directory);
                for name in names.iter().map(String::as_str) {
                    if !name.starts_with('.') { continue; }
                    let base=normalize(directory,name)?;
                    for suffix in &suffixes {
                        let candidate=format!("{base}{suffix}");
                        if self.file(&candidate)? { pending.push(candidate);break; }
                    }
                }
            }
            closure.insert(file);
        }
        let mut found=BTreeMap::new();
        for path in closure { found.insert(key_relative(&path)?,path); }
        let fixtures=provider["fixtures"].as_object().ok_or(Invalid)?;
        let inputs=strings(&RECEIPTS.probe["receiptInputs"])?;
        let additional=strings(&provider["schemas"])?.into_iter()
            .chain(fixtures.iter().map(|(_,value)|value.as_str().unwrap_or_default()));
        for name in additional {
            found.insert(name.into(),library_path(name)?);
        }
        for name in inputs {
            let code=child(BASE,name);
            let key=code.replace('/',std::path::MAIN_SEPARATOR_STR);
            found.insert(key,library_path(&code)?);
        }
        let mut ordered=found.into_iter().collect::<Vec<_>>();
        ordered.sort_unstable_by(|(left,_),(right,_)|utf16(left,right));
        let mut rows=Vec::with_capacity(ordered.len());
        for (name,path) in ordered {
            checkpoint(self.cancelled)?;
            let (digest,_)=self.read(&path,false)?;
            rows.push(JsonValue::Array(vec![name.into(),digest.into()]));
        }
        let mut object=JsonValue::Object(Default::default());
        let properties=object.as_object_mut().ok_or(Invalid)?;
        properties.insert("files",JsonValue::Array(rows));
        properties.insert("id",id.into());
        Ok(sha256_hex(object.to_string().as_bytes()))
    }
}

fn read_exact(workspace:&Workspace,path:&str,facts:&EntryFacts,maximum:u64,retain:bool,cancelled:&dyn Fn()->bool)
    -> Result<(String,Option<String>),RegistryError> {
    let mut hash=Sha256::new();
    let mut bytes=retain.then(||Vec::with_capacity(facts.byte_length() as usize));
    let observed=workspace.observe_entry_bytes(path,maximum,facts,cancelled,&mut |chunk|{
        hash.update(chunk);
        if let Some(bytes)=&mut bytes { bytes.extend_from_slice(chunk); }
    }).map_err(observation_error)?;
    if observed!=IndexedRead::Observed { return Err(Changed); }
    let text=bytes.map(String::from_utf8).transpose().map_err(|_|Invalid)?;
    Ok((hex_lower(&hash.finalize()),text))
}

impl ReceiptWorkspace {
    fn open(root:&Path,cancelled:&dyn Fn()->bool) -> Result<Self,RegistryError> {
        let ancestry=ancestry(root,cancelled)?;
        let workspace=Workspace::new(root).map_err(observation_error)?;
        if Some(&directory_facts(&workspace,cancelled)?)!=ancestry.first() { return Err(Changed); }
        Ok(Self{root:root.into(),workspace,ancestry,observations:BTreeMap::new()})
    }

    fn stamp(&mut self,id:&str,key:&str,declared:&str,cancelled:&dyn Fn()->bool) -> Result<String,RegistryError> {
        let path=format!("{id}/{key}.json");
        let facts=self.workspace.entry_facts(&path,cancelled).map_err(observation_error)?.ok_or(Missing)?;
        if facts.directory||facts.link_count()!=1||facts.byte_length()>RECEIPTS.receipt_bound { return Err(Unavailable); }
        let (_,text)=read_exact(&self.workspace,&path,&facts,RECEIPTS.receipt_bound,true,cancelled)?;
        let mut value=decode(text.as_deref().ok_or(Invalid)?,RECEIPTS.receipt_bound as usize,cancelled)?;
        RECEIPTS.record.validate_value(&value).map_err(|_|Invalid)?;
        if string(&value,"id")?!=id||string(&value,"key")?!=key { return Err(Changed); }
        let parts=value.as_object_mut().and_then(|object| object.get_mut("parts")).ok_or(Invalid)?;
        canonicalize(parts,cancelled,&javascript_key)?;
        let digest=sha256_hex(parts.to_string().as_bytes());
        let stamp=format!("{declared}+{}",&digest[..32]);
        if string(&value,"stamp")?!=stamp { return Err(Changed); }
        self.observations.insert(path,facts);
        Ok(stamp)
    }

    fn recheck(&self,cancelled:&dyn Fn()->bool) -> Result<(),RegistryError> {
        if ancestry(&self.root,cancelled)?!=self.ancestry { return Err(Changed); }
        for (path,facts) in &self.observations {
            checkpoint(cancelled)?;
            if self.workspace.entry_facts(path,cancelled).map_err(observation_error)?.as_ref()!=Some(facts) { return Err(Changed); }
        }
        if Some(&directory_facts(&self.workspace,cancelled)?)!=self.ancestry.first() { return Err(Changed); }
        Ok(())
    }
}

fn normalize(base:&str,path:&str) -> Result<String,RegistryError> {
    if path.starts_with('/')||path.contains(['\\','\0',':']) { return Err(Unavailable); }
    let mut parts=base.split('/').filter(|part|!part.is_empty()).collect::<Vec<_>>();
    for part in path.split('/') {
        match part {
            ""|"."=>{},
            ".."=>{parts.pop().ok_or(Unavailable)?;},
            part if ordinary_segment(part)=>parts.push(part),
            _=>return Err(Unavailable),
        }
    }
    if parts.is_empty() { return Err(Unavailable); }
    Ok(parts.join("/"))
}

fn key_relative(path:&str) -> Result<String,RegistryError> {
    let library=string(&LAW.roster,"workspaceLibraryPath")?.split('/').collect::<Vec<_>>();
    let path=path.split('/').collect::<Vec<_>>();
    let shared=library.iter().zip(&path).take_while(|(left,right)|left==right).count();
    Ok(library[shared..].iter().map(|_|"..").chain(path[shared..].iter().copied()).collect::<Vec<_>>().join(std::path::MAIN_SEPARATOR_STR))
}

fn utf16(left:&str,right:&str) -> Ordering { left.encode_utf16().cmp(right.encode_utf16()) }

fn javascript_key(left:&str,right:&str)->Ordering{
    match (js_index(left),js_index(right)) {
        (Some(left),Some(right))=>left.cmp(&right),
        (Some(_),None)=>Ordering::Less,
        (None,Some(_))=>Ordering::Greater,
        (None,None)=>utf16(left,right),
    }
}
