"""🧪 Exercise the actual pure Rust disk owner with the shared neutral vectors."""
from pathlib import Path
import json
import subprocess
import tempfile

ticket=Path(__file__).resolve().parent
repo=Path.cwd()
disk=repo/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/💽️disk"
fixture=json.loads((disk/"🧪️tests/admission.json").read_bytes())
policy=json.loads((disk/"../🧹️disk-watermark/🔣️.json").read_bytes())
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
rows=[]
for case in fixture["marks"]:
    base=policy["images" if case.get("image") else "platforms"]
    if not case.get("image"):base=base[case["platform"]]
    adjusted=case.get("override",{})
    if case.get("image"):adjusted=adjusted.get("images",{})
    def rule(key,overrides={}):
        values=dict(base[key],**overrides.get(key,{}))
        return f'Rule {{bytes:{values["bytes"]},percent:{values["percent"]}}}'
    values=(case["total"],policy["alignBytes"],rule("hard"),rule("hard",adjusted),rule("soft",adjusted))
    rows.append("assert_eq!(hard_bytes("+",".join(map(str,values))+"),"+str(case["expected"])+");")
for case in fixture["wait"]:
    def numbers(key):
        return "&["+(",".join("None" if value is None else f"Some({value})" for value in case.get(key,[])))+"]"
    values=(numbers("host"),numbers("image"),json.dumps(case.get("mode","")),json.dumps(case["expected"]),
            "&["+",".join(json.dumps(value) for value in case["notices"])+"]")
    rows.append("check("+",".join(values)+");")

messages=json.loads((disk/"../🧹️disk-watermark/🧬️schema/🔣️.json").read_bytes())["$defs"]["Messages"]["const"]["messages"]
volume='Volume {name:"test-volume".into(),free:16*1048576,minimum:32*1048576}'
for locale in ("en","de"):
    translations=",".join(f'{json.dumps(key)}=>{json.dumps(value[locale],ensure_ascii=False)}' for key,value in messages.items()
                          if key.startswith(("progress.","reason.")))
    lookup="|key| match key {"+translations+',_=>""}'
    for status in ("Pending","Observing","Cooling","Starting","Running"):
        progress=f'Progress::{status}' if status!="Running" else 'Progress::Running("cleanup".into())'
        detail=messages["progress."+status.lower()][locale] if status!="Running" else "cleanup"
        notice=f'Notice::Waiting{{volume:{volume},progress:{progress},elapsed:1500,maximum:59500}}'
        fields=dict(free="16 MiB",partition="test-volume",mark="32 MiB",progress=detail,seconds=2,maximum=60)
        template=messages["waiting"][locale]
        arguments=(notice,lookup,json.dumps("waiting"),json.dumps(template,ensure_ascii=False),json.dumps(template.format_map(fields),ensure_ascii=False))
        rows.append("check_notice("+",".join(arguments[:1])+",&"+",".join(arguments[1:])+");")
    for variant,key,fields in (
        ("Done","waitDone",dict(free="16 MiB",partition="test-volume")),
        ("Timeout","waitGaveUp",dict(free="16 MiB",reason=messages["reason.timeout"][locale])),
    ):
        template=messages[key][locale]
        arguments=(lookup,json.dumps(key),json.dumps(template,ensure_ascii=False),json.dumps(template.format_map(fields),ensure_ascii=False))
        rows.append(f'check_notice(Notice::{variant}({volume}),&'+",".join(arguments)+");")
prefix=f"#[path={json.dumps(str(disk/'kernel.rs'),ensure_ascii=False)}]\nmod kernel;\n"
harness=prefix+'''use kernel::*;
use std::cell::{Cell,RefCell};
fn check(host:&[Option<u64>],image:&[Option<u64>],mode:&str,expected:&str,notices:&[&str]){
    let step=Cell::new(0);
    let lines=RefCell::new(Vec::new());
    let observe=&mut ||match host.get(step.get()).copied().flatten() {
        Some(free)=>Observation::Measured {host:Volume{name:"host".into(),free,minimum:100},rust_image:
            image.get(step.get()).copied().flatten().map(|free|Volume{name:"image rust".into(),free,minimum:100})},
        None=>Observation::Unmeasurable,
    };
    let publish=||if mode=="gone-after-start"&&step.get()>0{Ok(None)}else{Ok(Some(match mode{
        "observe"|"disabled"=>Progress::Observing,"cooling"=>Progress::Cooling,"running"=>Progress::Starting,_=>Progress::Pending
    }))};
    let report=&mut |notice|lines.borrow_mut().push(match notice{
        Notice::Waiting{volume,progress,..}=>match progress{
            Progress::Pending if volume.name=="image rust"=>"image-pending",Progress::Pending=>"pending",
            Progress::Observing=>"observing",Progress::Cooling=>"cooling",Progress::Starting=>"starting",Progress::Running(_)=>"running",
        },
        Notice::Done(_)=>"done",Notice::Timeout(_)=>"timeout",
    });
    let outcome=wait(WaitRules{maximum_ms:1800000,progress_ms:5000,poll_ms:1000},observe,&publish,
        &||mode=="aborted-after-start"&&step.get()>0,report,
        &||if mode=="deadline-after-start"&&step.get()>0{1800000}else{step.get() as u64*1000},
        &mut |_|step.set(step.get()+1));
    let observed=match outcome{Outcome::Clear=>"clear",Outcome::Waited=>"waited",Outcome::NoController=>"no-controller",
        Outcome::GaveUp=>"gave-up",Outcome::Cancelled=>"cancelled",Outcome::Retained=>"retained"};
    assert_eq!(observed,expected);
    assert_eq!(lines.into_inner(),notices);
}

fn check_notice(notice:Notice, localized:&dyn Fn(&str)->&'static str, expected_key:&str, template:&str, expected:&str){
    let (key, values)=notice_content(&notice,localized);
    assert_eq!(key,expected_key);
    let expanded=values.into_iter().fold(template.to_owned(),|text,(name,value)|text.replace(&format!("{{{name}}}"),&value));
    assert_eq!(expanded,expected);
}
fn main(){
'''+ "\n".join(rows)+'''
    assert_eq!(format_bytes(16.0*1048576.0),"16 MiB");
}
'''
with tempfile.TemporaryDirectory(prefix="disk-kernel-",dir=ticket/"🗑️generated") as scratch:
    temporary=Path(scratch)
    source=temporary/"driver.rs"
    source.write_text(harness)
    binary=temporary/"driver"
    subprocess.run([rustc,"--edition=2021",source,"-o",binary],check=True)
    subprocess.run([binary],check=True)
print(json.dumps({"marks":len(fixture["marks"]),"waits":len(fixture["wait"]),"format":1,"noticeLocales":14}))
