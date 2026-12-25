"""⏳️ Puts the starvation guard into the shared command job of every given source tree, beside other workers changes: frozen-guard.py <root>..."""
import sys
J="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs"
for root in sys.argv[1:]:
    p=root+"/"+J;s=open(p).read()
    if "starved_turns" in s: continue
    a=s.index("publication_delivered: bool,");s=s[:a]+"starved_turns: u32,\n    pub(super) "+s[a:]
    b=s.index("publication_delivered: false,");s=s[:b]+"starved_turns: 0,\n            "+s[b:]
    old='''funding","retained command normal-work demand exceeds its original funding")); return Ok(None); }
                    cx.consume_fuel(1);
                    return Ok(None);'''
    assert s.count(old)==1
    s=s.replace(old,'''funding","retained command normal-work demand exceeds its original funding")); return Ok(None); }
                    self.starved_turns += 1;
                    let starved = (self.starved_turns >= STARVED_TURNS).then(|| Fault::new(semio_framework::FaultOrigin::Framework, "interactive-job.command-starved", format!("{} got no turn that carries its next step: needs {demand:?}, granted {:?}", work.tool_id(), cx.retained_grant())));
                    if let Some(fault) = starved { self.reducer_fault(fault); return Ok(None); }
                    cx.consume_fuel(cx.fuel_remaining());
                    return Ok(None);''')
    s=s.replace("                let step = match work.step_with_instance_owner(","                self.starved_turns = 0;\n                let step = match work.step_with_instance_owner(",1)
    k=s.index("/// 📮️ The fault one refused reducer step publishes")
    s=s[:k]+"/// ⏳️ Consecutive turns a command may wait for a grant that carries its next step before it ends with the figures instead of waiting on.\nconst STARVED_TURNS: u32 = 256;\n\n"+s[k:]
    open(p,"w").write(s);print("patched",root)
O="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🧯️raw-allocation-close-oracle/🦀️.rs"
for root in sys.argv[1:]:
    p=root+"/"+O;s=open(p).read()
    if "starved_turns" not in s: open(p,"w").write(s.replace("publication_delivered: false,","starved_turns: 0,\n    publication_delivered: false,",1))
