
import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";

const root="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/";
const name="native-capacity-fully-funded-lane-loan-1349";
const output=join(import.meta.dir,"🗑️generated",name);
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const changes=[
  ["policy.rs",[
    ["Admit { jobs: u64, memory: u64, reason: &'static str }","Admit { jobs: u64, memory: u64, reason: &'static str, admission: Option<Value> }"],
    ['matches!(reason,"fits" | "reduced" | "override" | "light-lane")','matches!(reason,"fits" | "reduced" | "override" | "light-lane" | "lane-loan")'],
    ['    Ok(Choice::Admit { jobs, memory, reason: match reason { "reduced" => "reduced", "override" => "override", "shrunk" => "shrunk", "light-lane" if memory<wanted => "shrunk", _ => "fits" } })',
     [
       '    let admission = if reason == "lane-loan" {',
       '        let trace = &own["trace"];',
       '        if trace["rule"] != "lane-loan" { return Err(Error::InvalidObservation("lane loan rule")); }',
       '        let available = host["availableMegabytes"].as_u64().ok_or(Error::InvalidObservation("host available"))?;',
       '        let spare = trace["spareMegabytes"].as_f64().ok_or(Error::InvalidObservation("lane loan spare memory"))?;',
       '        let ahead = trace["ahead"].as_u64().ok_or(Error::InvalidObservation("lane loan queue position"))?;',
       '        Some(serde_json::json!({"reason":"lane-loan","rule":"lane-loan","availableMegabytes":available,"spareMegabytes":spare,"ahead":ahead}))',
       '    } else { None };',
       '    Ok(Choice::Admit { jobs, memory, admission, reason: match reason { "lane-loan" => "lane-loan", "reduced" => "reduced", "override" => "override", "shrunk" => "shrunk", "light-lane" if memory<wanted => "shrunk", _ => "fits" } })'
     ].join("\n")]
  ]],
  ["🦀️.rs",[
    ["        let (jobs, memory, reason) = match policy::pick","        let (jobs, memory, reason, admission) = match policy::pick"],
    ["            policy::Choice::Admit {jobs,memory,reason} => { self.unreachable_since = None; (jobs,memory,reason) }",
     "            policy::Choice::Admit {jobs,memory,reason,admission} => { self.unreachable_since = None; (jobs,memory,reason,admission) }"],
    ['        if self.retained { row["retainReservation"]=true.into(); }',
     '        if let Some(admission) = admission { row["admission"] = admission; }\n        if self.retained { row["retainReservation"]=true.into(); }']
  ]]
];
const fmt=Bun.which("rustfmt")??join(process.env.CARGO_HOME??join(homedir(),".cargo"),"bin",process.platform==="win32"?"rustfmt.exe":"rustfmt");
const edits=[];
for(const [file,replacements] of changes){
    const path=root+file;
    const before=readFileSync(path,"utf8");
    let source=before;
    for(const [old,updated] of replacements){
        if(source.split(old).length!==2)throw Error("Native admission source drift: "+path);
        source=source.replace(old,updated);
    }
    const check=Bun.spawnSync([fmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source)});
    if(check.exitCode!==0)throw Error(check.stderr.toString());
    const live=sha(before);
    if(sha(readFileSync(path))!==live)throw Error("Native admission preimage moved: "+path);
    edits.push({row:[path,live,live,sha(source)],source});
}
mkdirSync(output);
mkdirSync(join(output,"objects"));
for(const {row,source} of edits)writeFileSync(join(output,"objects",row[3]),source,{flag:"wx"});
const manifest=JSON.stringify(edits.map(x=>x.row),null,2)+"\n";
writeFileSync(join(output,"updates.json"),manifest,{flag:"wx"});
console.log(JSON.stringify({name,digest:sha(manifest),files:edits.length}));
