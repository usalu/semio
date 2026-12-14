
import {mkdirSync, writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {homedir} from "node:os";
import {join} from "node:path";
const generated=join(import.meta.dir,"🗑️generated");
const source=join(generated,"bim-build-1306");
const name="house-ifc4-paid-empty-aggregate-delta";
const stage=join(generated,name);
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const inventory=await Bun.file(join(source,"inventory.json")).json();
const [path,live,before]=inventory.find(([file])=>file.includes("🗄️stdio")&&file.endsWith("🧬️schema/📸️snapshot/🦀️.rs"));
let rust=await Bun.file(join(source,"objects",before)).text();
if(hash(rust)!==before)throw Error("Staged snapshot preimage mismatch");
const cases=[
    ["Admits a nonempty collection, up to 1024 children","Admits an aggregate of up to 1024 children"],
    ["extent == 0 || extent > 1024","extent > 1024"],
    ["    #[test]\n    fn bounded_aggregate_moves_funded_children_and_retires_output()",[
        "    #[test]",
        "    fn empty_aggregate_requires_a_funded_transfer_without_allocating_backing() {",
        "        use semio_framework_value::retirement::controlled::ControlledRetirement;",
        "        let one = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };",
        "        let stock = RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 65536, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 64 };",
        "        let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), stock, || Some(1), 1000, 64);",
        "        let mut owner = caller.turn(one, |cx| Ok(Ifc4AggregateReceiver::new(0, cx))).unwrap().unwrap();",
        "        assert!(caller.turn(one, |cx| Ok(owner.as_mut().unwrap().reserve(cx))).unwrap().unwrap());",
        "        let denied = RetainedCloneGrant { maximum_items: 0, ..one };",
        "        assert!(caller.turn(denied, |cx| Ok(owner.as_mut().unwrap().take(cx))).unwrap().unwrap().is_none());",
        "        let value = caller.turn(one, |cx| Ok(owner.as_mut().unwrap().take(cx))).unwrap().unwrap().unwrap();",
        "        assert!(matches!(&value, IfcValue::Aggregate(children) if children.is_empty() && children.capacity() == 0));",
        "        let mut value = ControlledRetirement::retain(value);",
        "        for _ in 0..16 {",
        "            if value.terminal_is_empty() { break; }",
        "            caller.retirement_turn(stock, |cx| {",
        "                let demand = value.selected_demand(stock.maximum_copy_bytes)?;",
        "                semio_framework_job::close_original_effect_step(cx, demand, |effect| value.step(effect.grant().maximum_copy_bytes, effect))",
        "            }).unwrap();",
        "        }",
        "        assert!(value.terminal_is_empty());",
        "        caller.retirement_turn(stock, |cx| Ok(Ifc4AggregateReceiver::close_slot(&mut owner, cx))).unwrap().unwrap();",
        "        assert!(owner.is_none());",
        "        caller.retire(stock);",
        "    }",
        "",
        "    #[test]",
        "    fn bounded_aggregate_moves_funded_children_and_retires_output()"
    ].join("\n")]
];
for(const [a,b] of cases){
    if(rust.split(a).length!==2)throw Error("Snapshot source preimage mismatch: "+a);
    rust=rust.replace(a,b);
}
const fmt=Bun.which("rustfmt")??join(process.env.CARGO_HOME??join(homedir(),".cargo"),"bin",process.platform==="win32"?"rustfmt.exe":"rustfmt");
const check=Bun.spawnSync([fmt,"--edition","2024","--emit","stdout","--config","skip_children=true"],{stdin:Buffer.from(rust)});
if(check.exitCode!==0)throw Error(check.stderr.toString());
mkdirSync(stage);
mkdirSync(join(stage,"objects"));
const after=hash(rust);
writeFileSync(join(stage,"objects",after),rust,{flag:"wx"});
const manifest=JSON.stringify([[path,live,before,after]],null,2)+"\n";
writeFileSync(join(stage,"updates.json"),manifest,{flag:"wx"});
console.log(JSON.stringify({stage:name,manifest:hash(manifest),after}));
