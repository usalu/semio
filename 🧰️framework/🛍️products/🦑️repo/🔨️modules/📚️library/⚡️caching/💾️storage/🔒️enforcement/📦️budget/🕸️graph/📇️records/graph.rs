//! 🧩️ Assembles bounded whole-graph JSON from authenticated records in producer order.

use serde::de::{Deserialize, Deserializer, IgnoredAny, MapAccess, Visitor};
use serde_json::value::RawValue;
use std::collections::BTreeSet;

#[derive(serde::Deserialize)]
struct Header<'a> {
    #[serde(borrow)]
    graph: &'a RawValue,
}

struct Keys(Vec<String>);

impl<'de> Deserialize<'de> for Keys {
    fn deserialize<D:Deserializer<'de>>(input:D) -> Result<Self,D::Error> {
        struct Object;
        impl<'de> Visitor<'de> for Object {
            type Value=Keys;
            fn expecting(&self,f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("a graph object") }
            fn visit_map<A:MapAccess<'de>>(self,mut input:A) -> Result<Keys,A::Error> {
                let mut keys=Vec::new();
                while let Some((key,_))=input.next_entry::<String,IgnoredAny>()? { keys.push(key); }
                Ok(Keys(keys))
            }
        }
        input.deserialize_map(Object)
    }
}

#[derive(Default)]
struct MemberOrder {
    names:BTreeSet<String>,
    last_index:Option<u32>,
    text:bool,
}

impl MemberOrder {
    fn insert(&mut self, name:&str) -> Result<(),i32> {
        if name=="__proto__" || !self.names.insert(name.to_owned()) { return Err(75); }
        let index=name.parse::<u32>().ok().filter(|index| *index!=u32::MAX && index.to_string()==name);
        if let Some(index)=index {
            if self.text || self.last_index.is_some_and(|last|last>=index) { return Err(75); }
            self.last_index=Some(index);
        } else {
            self.text=true;
        }
        Ok(())
    }
}

pub(super) struct Assembly<'a> {
    bytes:Vec<u8>,
    maximum:usize,
    stopped:&'a dyn Fn()->bool,
    order:MemberOrder,
    has_items:bool,
}

impl<'a> Assembly<'a> {
    pub(super) fn start(source:&[u8], maximum:usize, stopped:&'a dyn Fn()->bool) -> Result<Self,i32> {
        let header:Header<'_>=serde_json::from_slice(source).map_err(|_|75)?;
        let Keys(keys)=serde_json::from_str(header.graph.get()).map_err(|_|75)?;
        let mut order=MemberOrder::default();
        for name in keys {
            if stopped() { return Err(130); }
            if matches!(name.as_str(),"projects"|"dependencies"|"externalNodes") { return Err(75); }
            order.insert(&name)?;
        }
        let mut graph=Self {bytes:Vec::new(),maximum,stopped,order:MemberOrder::default(),has_items:false};
        graph.append(b"{")?;
        graph.items(interior(header.graph.get().as_bytes(),b'{',b'}')?)?;
        if graph.has_items { graph.append(b",")?; }
        graph.append(br#""projects":{"#)?;
        graph.has_items=false;
        Ok(graph)
    }

    pub(super) fn project(&mut self,name:&str, record:&[u8]) -> Result<(),i32> {
        self.order.insert(name)?;
        self.items(serde_json::to_string(name).map_err(|_|75)?.as_bytes())?;
        self.append(b":")?;
        self.append(record)
    }

    pub(super) fn dependencies(&mut self) -> Result<(),i32> {
        self.append(br#"},"dependencies":["#)?;
        self.has_items=false;
        Ok(())
    }

    pub(super) fn edges(&mut self,record:&[u8]) -> Result<(),i32> {
        self.items(interior(record,b'[',b']')?)
    }

    pub(super) fn external_nodes(&mut self) -> Result<(),i32> {
        self.append(br#"],"externalNodes":{"#)?;
        self.order=MemberOrder::default();
        self.has_items=false;
        Ok(())
    }

    pub(super) fn external(&mut self,record:&[u8]) -> Result<(),i32> {
        let Keys(keys)=serde_json::from_slice(record).map_err(|_|75)?;
        for name in keys {
            if (self.stopped)() { return Err(130); }
            self.order.insert(&name)?;
        }
        self.items(interior(record,b'{',b'}')?)
    }

    pub(super) fn finish(mut self, has_external:bool) -> Result<Vec<u8>,i32> {
        self.append(if has_external { b"}}" } else { b"]}" })?;
        Ok(self.bytes)
    }

    fn items(&mut self, part:&[u8]) -> Result<(),i32> {
        if part.iter().all(u8::is_ascii_whitespace) { return Ok(()); }
        if self.has_items { self.append(b",")?; }
        self.append(part)?;
        self.has_items=true;
        Ok(())
    }

    fn append(&mut self,part:&[u8]) -> Result<(),i32> {
        if (self.stopped)() { return Err(130); }
        if part.len()>self.maximum.saturating_sub(self.bytes.len()) { return Err(75); }
        self.bytes.extend_from_slice(part);
        Ok(())
    }
}

fn interior(mut bytes:&[u8],open:u8,close:u8) -> Result<&[u8],i32> {
    while bytes.first().is_some_and(u8::is_ascii_whitespace) { bytes=&bytes[1..]; }
    while bytes.last().is_some_and(u8::is_ascii_whitespace) { bytes=&bytes[..bytes.len()-1]; }
    bytes.strip_prefix(&[open]).and_then(|part|part.strip_suffix(&[close])).ok_or(75)
}
