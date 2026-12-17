//! 🖨️ Renders the selected workers using the fleet's authored language catalogue.

use super::{number, row_text, CONTRACT, Value};
use semio_framework_pack_json::to_string;
use semio_framework_repo_dashboard_fleet::store::format_template;

struct Renderer<'a> {
    language: &'a str,
    messages: &'a Value,
    findings: &'a Value,
}

fn field(row: &Value, key: &str) -> String {
    row.get(key).map_or_else(|| "undefined".into(), |value| {
        value.as_str().map_or_else(|| to_string(value), str::to_owned)
    })
}

fn default_field(row: &Value, key: &str, fallback: &str) -> String {
    if row[key].is_null() { fallback.into() } else { field(row,key) }
}

fn disk_bytes(mut bytes: f64) -> String {
    let units = ["B","KiB","MiB","GiB","TiB"];
    let mut unit = 0;
    while bytes >= 1024.0 && unit < units.len()-1 {
        bytes /= 1024.0;
        unit += 1;
    }
    let display = if unit == 0 {bytes.round()} else {(bytes*100.0).round()/100.0};
    format!("{display} {}",units[unit])
}

impl Renderer<'_> {
    fn say<const N: usize>(&self, key: &str, fields: [(&str,String);N]) -> String {
        let values = fields.each_ref().map(|(key,value)|(*key,value.as_str()));
        let template = self.messages[key][self.language].as_str().unwrap_or_default();
        format_template(template,&values)
    }

    fn duration(&self, seconds: u64) -> String {
        let (key,value) = if seconds < 120 {("unit.s",seconds.to_string())}
            else if seconds < 7200 {("unit.min",((seconds+30)/60).to_string())}
            else {
                let tenths = seconds.saturating_add(180)/360;
                ("unit.h",format!("{}.{}",tenths/10,tenths%10))
            };
        self.say(key,[("n",value)])
    }

    fn memory(&self, row: &Value) -> String {
        let memory = &row["memory"];
        if memory.is_null() { return self.say("workers.memory.none",[]); }
        if memory["absent"]==true { return self.say("workers.memory.nowarden",[]); }
        let age = number(memory,"ageSeconds");
        if age > number(self.findings,"workerMemoryStaleSeconds") {
            return self.say("workers.warden.stale",[("age",self.duration(age))]);
        }
        let counters = &memory["counters"];
        self.say("workers.memory",[
            ("available",field(memory,"availableMegabytes")),("swap",default_field(memory,"swapUsedMegabytes","?")),
            ("compressed",default_field(memory,"compressedMegabytes","?")),
            ("level",self.say(&format!("workers.level.{}",row_text(memory,"level")),[])),
            ("mode",self.say(&format!("workers.mode.{}",row_text(memory,"mode")),[])),
            ("suspended",field(counters,"suspended")),("resumed",field(counters,"resumed")),("cancelled",field(counters,"cancelled")),
        ])
    }

    fn tree(&self, row: &Value) -> String {
        let Some(tree) = row.get("tree") else { return String::new(); };
        if tree.is_null() { return self.say("workers.tree.unknown",[]); }
        let verdict = row_text(tree,"verdict");
        if verdict == "stale" { return self.say("workers.tree.old",[("files",field(tree,"files"))]); }
        if number(tree,"files")==0 { return self.say("workers.tree.same",[("reference",field(tree,"reference"))]); }
        self.say("workers.tree.differs",[
            ("reference",field(tree,"reference")),("files",field(tree,"files")),("there",field(tree,"onlyThere")),
            ("here",field(tree,"onlyHere")),("verdict",self.say(&format!("workers.tree.verdict.{verdict}"),[])),
            ("stale",if tree["stale"]==true {self.say("workers.tree.stale",[])} else {String::new()}),
        ])
    }

    fn mapping(&self, row: &Value) -> String {
        let mapping = &row["mapping"];
        if mapping.is_null() {return String::new();}
        let granted = field(mapping,"sharedGrants");
        let waited = self.duration(number(mapping,"sharedWaitedSeconds"));
        let exclusive = self.duration(number(mapping,"exclusiveHeldSeconds"));
        let age = self.duration(number(mapping,"ageSeconds"));
        if number(mapping,"waiting")==0 {
            return self.say("workers.mapping.calm",[
                ("granted",granted),("waited",waited),("exclusive",exclusive),("age",age),
                ("longest",self.duration(number(mapping,"sharedLongestSeconds"))),
            ]);
        }
        let holder = mapping["holderKind"].as_str().map_or_else(String::new,|kind| self.say("workers.mapping.holder",[
            ("kind",self.say(&format!("workers.mapping.kind.{kind}"),[])),("pid",default_field(mapping,"holderPid","0")),
            ("command",mapping["holderCommand"].as_str().map_or_else(String::new,|command|format!(" ({command})"))),
            ("held",self.duration(number(mapping,"holderSeconds"))),("queued",default_field(mapping,"queued","0")),
        ]));
        let step = mapping["step"].as_str().unwrap_or("grant");
        self.say("workers.mapping.waiting",[
            ("waiting",field(mapping,"waiting")),("step",self.say(&format!("workers.mapping.step.{step}"),[])),
            ("longest",self.duration(number(mapping,"longestWaitedSeconds"))),("holder",holder),
            ("granted",granted),("waited",waited),("exclusive",exclusive),("age",age),
        ])
    }

    fn recent(&self, row: &Value) -> String {
        let recent = &row["recent"];
        if recent.is_null() {return String::new();}
        let parts = ["ok","failed","stalled","timedOut"].into_iter().filter(|key| number(recent,key)>0)
            .map(|key| self.say(&format!("workers.recent.{key}"),[("count",field(recent,key))])).collect::<Vec<_>>().join(", ");
        self.say("workers.recent",[
            ("hours",field(recent,"hours")),("parts",parts),("duration",self.duration(number(recent,"seconds"))),
        ])
    }

    fn host(&self, row: &Value) -> String {
        let host = &row["hostName"];
        if host.is_null() {return String::new();}
        let others = host["others"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");
        self.say(&format!("workers.host.{}",row_text(host,"state")),[("label",default_field(host,"label","-")),("others",others)])
    }

    fn collect(&self, row: &Value) -> String {
        let result = &row["collect"];
        if result.is_null() {return String::new();}
        self.say(&format!("workers.collect.{}",row_text(result,"state")),[
            ("age",self.duration(number(result,"ageSeconds"))),("freed",disk_bytes(result["bytes"].as_f64().unwrap_or_default())),
            ("dry",if result["dryRun"]==true {self.say("workers.collect.dry",[])} else {String::new()}),
        ])
    }

    fn disk(&self, row: &Value) -> String {
        let disk = &row["disk"];
        if disk.is_null() {return String::new();}
        let age = number(disk,"ageSeconds");
        if age > number(self.findings,"workerDiskStaleSeconds") {
            return self.say("workers.disk.stale",[("age",self.duration(age))]);
        }
        self.say("workers.disk",[
            ("free",disk_bytes(disk["freeBytes"].as_f64().unwrap_or_default())),
            ("total",disk_bytes(disk["totalBytes"].as_f64().unwrap_or_default())),
            ("images",disk_bytes(disk["imagesBytes"].as_f64().unwrap_or_default())),
            ("tickets",disk_bytes(disk["ticketOutputBytes"].as_f64().unwrap_or_default())),
        ])
    }

    fn row(&self, row: &Value) -> String {
        let age = |key: &str| row[key].as_u64().map_or_else(||"-".into(),|seconds|self.duration(seconds));
        self.say("workers.row",[
            ("origin",field(row,"origin")),("platform",default_field(row,"platform","-")),
            ("state",self.say(&format!("workers.state.{}",if row_text(row,"liveness")=="ready"&&row["tree"]["verdict"].as_str()==Some("retired"){"readyRetired".to_owned()}else if row_text(row,"liveness")=="ready"&&!row["degraded"].is_null(){"readyDegraded".to_owned()}else{row_text(row,"liveness").to_string()}),[("withheld",row["degraded"]["capabilitiesWithheld"].as_array().map_or_else(String::new,|list|list.iter().filter_map(|item|item.as_str()).collect::<Vec<_>>().join(", ")))])),("stage",default_field(row,"stage","-")),
            ("index",field(row,"stageIndex")),("count",field(row,"stageCount")),("attempts",field(row,"attempts")),
            ("record",age("recordAgeSeconds")),("machine",age("heartbeatAgeSeconds")),("memory",self.memory(row)),
            ("tree",self.tree(row)),("mapping",self.mapping(row)),("recent",self.recent(row)),
            ("host",self.host(row)),("disk",self.disk(row)),("collect",self.collect(row)),
            ("refusal",if row["refusal"].is_null() {String::new()} else {
                self.say("workers.refusal",[("reason",field(&row["refusal"],self.language))])
            }),
            ("fault",if row["fault"].is_null() {String::new()} else {
                self.say("workers.fault",[("fault",field(row,"fault"))])
            }),
        ])
    }
}

pub(super) fn render(language: &str, report: &Value) -> String {
    let renderer = Renderer { language, messages:&CONTRACT["messages"], findings:&CONTRACT["findings"] };
    let states = ["ready","working","idle","silent","offline","absent"];
    let mut output = renderer.say("workers",states.map(|state|(state,field(&report["counts"],state))));
    for row in report["rows"].as_array().into_iter().flatten() {
        output.push('\n');
        output.push_str(&renderer.row(row));
    }
    output
}
