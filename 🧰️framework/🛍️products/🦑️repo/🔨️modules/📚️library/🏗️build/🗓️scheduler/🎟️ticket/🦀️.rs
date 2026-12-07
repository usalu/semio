//! 🎟️ Owns one repository scheduler ticket and its generation-fenced lifecycle.
use semio_framework_schema_validator::OwnedJsonSchemaValidator;
pub use serde_json::Value;
use std::{io,sync::LazyLock};

static SCHEMA: LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).expect("scheduler schema"));
static REQUEST: LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(|| {
    OwnedJsonSchemaValidator::compile(&serde_json::json!({"definitions":SCHEMA["definitions"],"$ref":"#/definitions/JobRequest"}).to_string())
        .expect("scheduler request schema")
});

pub fn policy()->&'static Value { &SCHEMA["definitions"]["Policy"]["const"] }
fn timing(name:&str)->u64 { policy()[name].as_u64().expect("scheduler timing") }
fn invalid(message:&'static str)->io::Error { io::Error::new(io::ErrorKind::InvalidData,message) }

/// 📥 A closed scheduler request with a process identity supplied only by the native writer.
#[derive(Clone)]
pub struct TicketRequest(Value);

impl TicketRequest {
    pub fn parse(document:&str)->io::Result<Self> {
        REQUEST.validate_json(document).map_err(io::Error::other)?;
        let mut row:Value=serde_json::from_str(document)?;
        row.as_object_mut().expect("validated request").remove("process");
        Ok(Self(row))
    }
    pub fn id(&self)->&str { self.0["id"].as_str().expect("validated ticket") }
    fn retry(&self,attempt:u64)->io::Result<Self> {
        let mut next=self.0.clone();
        next["id"]=format!("{}~{attempt}",self.id()).into();
        Self::parse(&next.to_string())
    }
    fn split(&self)->io::Result<Self> {
        let mut next=self.0.clone();
        next.as_object_mut().expect("validated request").remove("merge");
        next["id"]=format!("{}~split",self.id()).into();
        Self::parse(&next.to_string())
    }
    fn may_split(&self)->bool { self.0.get("merge").is_some() }
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Exit { Ok, Failed, Cancelled, MemoryExceeded, RunnerLost, Expired }

impl Exit {
    pub fn as_str(self)->&'static str {
        match self { Self::Ok=>"ok",Self::Failed=>"failed",Self::Cancelled=>"cancelled",Self::MemoryExceeded=>"memory-exceeded",Self::RunnerLost=>"runner-lost",Self::Expired=>"expired" }
    }
    fn read(value:&Value)->io::Result<Self> {
        [Self::Ok,Self::Failed,Self::Cancelled,Self::MemoryExceeded,Self::RunnerLost,Self::Expired].into_iter()
            .find(|exit|value==exit.as_str()).ok_or_else(||invalid("scheduler exit"))
    }
}

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum PartExit { Ok, Failed, Split }

impl PartExit {
    fn as_str(self)->&'static str {
        match self { Self::Ok=>"ok",Self::Failed=>"failed",Self::Split=>"split" }
    }
}

#[derive(Clone,Debug,Eq,PartialEq)]
pub struct Progress { pub phase:String,pub done:u64,pub total:u64 }

impl Progress {
    fn document(&self)->Value { serde_json::json!({"phase":self.phase,"done":self.done,"total":self.total}) }
    fn read(value:&Value)->io::Result<Self> {
        Ok(Self {phase:value["phase"].as_str().ok_or_else(||invalid("phase"))?.into(),
            done:value["done"].as_u64().ok_or_else(||invalid("progress done"))?,
            total:value["total"].as_u64().ok_or_else(||invalid("progress total"))?})
    }
}

pub struct Completion { pub exit:Exit,pub observed_peak_megabytes:Option<u64>,pub reason:Option<String> }

impl Completion {
    pub fn from_exit(exit:Exit)->Self { Self {exit,observed_peak_megabytes:None,reason:None} }
}

#[path="../📈️learn/🦀️.rs"]
pub mod estimates;

#[path="transition.rs"]
mod transition;
pub use transition::{Action, Reply, Ticket, Position};

#[path="lifecycle.rs"]
mod lifecycle;
pub use lifecycle::{run, run_merged, Error, Ledger, MergedWorkDone, Notice, TicketOutcome, TicketPorts, WorkContext, WorkDone};
