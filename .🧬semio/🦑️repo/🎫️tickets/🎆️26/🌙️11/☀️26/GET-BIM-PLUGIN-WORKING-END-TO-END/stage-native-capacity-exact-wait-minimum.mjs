
import {createHash} from "node:crypto";
import {mkdirSync, readFileSync, writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";

const path="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🚪️selection/notice.rs";
const name="native-capacity-exact-wait-minimum-1347";
const output=join(import.meta.dir,"🗑️generated",name);
const sha=bytes=>createHash("sha256").update(bytes).digest("hex");
const old=readFileSync(path,"utf8");
const changes=[
    [
      '    measure(policy.plan.document(), &pending.waiter["request"], pending.arrived_at, host, roster, full, now)',
      '    measure_required(policy.plan.document(), &pending.waiter["request"], pending.arrived_at, host, roster, full, now, pending.minimum_memory as f64)'
    ],
    [
      'pub fn measure(policy: &Value, request: &Value, arrived_at: u64, host: &Value, roster: &Roster, full: &Value, now: u64) -> Option<Box<Facts>> {\n',
      'pub fn measure(policy: &Value, request: &Value, arrived_at: u64, host: &Value, roster: &Roster, full: &Value, now: u64) -> Option<Box<Facts>> {\n    measure_required(policy, request, arrived_at, host, roster, full, now, 0.)\n}\n\nfn measure_required(policy: &Value, request: &Value, arrived_at: u64, host: &Value, roster: &Roster, full: &Value, now: u64, required: f64) -> Option<Box<Facts>> {\n'
    ],
    [
      '    let minimum = request["minimumMegabytes"].as_f64().unwrap_or(booked).min(booked);\n    let least = request["floorMegabytes"].as_f64().unwrap_or(minimum).min(minimum);',
      '    let minimum = request["minimumMegabytes"].as_f64().unwrap_or(booked).min(booked).max(required);\n    let least = request["floorMegabytes"].as_f64().unwrap_or(minimum).min(minimum).max(required);'
    ]
];
let source=old;
for(const [before,after] of changes){
    if(source.split(before).length!==2)throw Error("Native Rust capacity wait source drift");
    source=source.replace(before,after);
}
const fmt=Bun.which("rustfmt")??join(process.env.CARGO_HOME??join(homedir(),".cargo"),"bin",process.platform==="win32"?"rustfmt.exe":"rustfmt");
const check=Bun.spawnSync([fmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(source)});
if(check.exitCode!==0)throw Error(check.stderr.toString());
const live=sha(old), updated=sha(source);
if(sha(readFileSync(path))!==live)throw Error("Native notice source changed during staging");
const manifest=JSON.stringify([[path,live,live,updated]],null,2)+"\n";
mkdirSync(output);
mkdirSync(join(output,"objects"));
writeFileSync(join(output,"objects",updated),source,{flag:"wx"});
writeFileSync(join(output,"updates.json"),manifest,{flag:"wx"});
console.log(JSON.stringify({name,manifest:sha(manifest),postimage:updated}));
