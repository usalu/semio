"""⏸️ Writes the rule into paused-heal-leaves-deliberate-stops-stage (once, after paused-heal-fixture.py). Never touches live."""
import os
T=os.path.expanduser('~/.local/share/semio/paused-heal-leaves-deliberate-stops-stage/tree/')+'🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/';M,H='🕸️mesh/','🚑️healer/'
def edit(p,old,new):
    t=open(T+p,encoding='utf-8').read();assert t.count(old)==1,(p,old[:90],t.count(old));open(T+p,'w',encoding='utf-8').write(t.replace(old,new))
J=M+'🟨️.mjs'
edit(J,''' const out=run("ps",platform==="macos"?["-axo","pid=,ppid=,uid=,stat=,comm="]:["-eo","pid=,ppid=,uid=,stat=,comm="]);
 return out.stdout.split("\\n").map(line=>line.trim().match(/^(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\S+)\\s+(.+)$/u)).filter(Boolean).map(match=>({pid:Number(match[1]),ppid:Number(match[2]),uid:Number(match[3]),stat:match[4],comm:basename(match[5]).slice(0,128)}));
};''',''' const out=run("ps",platform==="macos"?["-axo","pid=,ppid=,uid=,stat=,tty=,comm="]:["-eo","pid=,ppid=,uid=,stat=,tty=,comm="]);
 return out.stdout.split("\\n").map(line=>line.trim().match(/^(\\d+)\\s+(\\d+)\\s+(\\d+)\\s+(\\S+)\\s+(\\S+)\\s+(.+)$/u)).filter(Boolean).map(match=>({pid:Number(match[1]),ppid:Number(match[2]),uid:Number(match[3]),stat:match[4],tty:match[5],comm:basename(match[6]).slice(0,128)}));
};
/** 🖥️ What the process table says about one stop: `terminal` when the process has a controlling terminal (`tty` other than `??`, `?` or `-`), `traced` when a tracer holds it (macOS: `X` in `stat`; Linux: the tracing stop `t`). A pure function shared with the Rust twin and the Python oracle through the fixture.
 * @see ./🧪️tests/🧫️fixtures/🛟️paused.json */
export const meshStopFlagsV1=(platform,stat,tty)=>({terminal:!["??","?","-",""].includes(tty),traced:platform==="macos"?stat.includes("X"):stat.startsWith("t")});''')
edit(J,' const stopped=rows.filter(row=>row.stat.startsWith("T")&&',' const stopped=rows.filter(row=>(row.stat.startsWith("T")||platform==="linux"&&row.stat.startsWith("t"))&&')
edit(J,'return {pid:row.pid,ppid:row.ppid,comm:row.comm,stoppedForMs:nowMs-next[key],heldByWarden:held.has(row.pid)};','const flags=meshStopFlagsV1(platform,row.stat,row.tty);return {pid:row.pid,ppid:row.ppid,comm:row.comm,stoppedForMs:nowMs-next[key],heldByWarden:held.has(row.pid),...flags.terminal?{terminal:true}:{},...flags.traced?{traced:true}:{}};')
edit(J,'and whether the warden holds it on purpose (`heldByWarden`); longest','whether the warden holds it on purpose (`heldByWarden`) and, when true, `terminal` and `traced` ({@link meshStopFlagsV1}; on Linux the tracing stop `t` is listed too); longest')
edit(J,'a process the warden holds is only reported (`held`); one stopped','a process the warden holds is only reported (`held`), and so is one a tracer holds (`traced`) or that has a controlling terminal (`terminal`), since somebody may have stopped it on purpose; one stopped')
edit(J,'plan={calm,resume:[],held:[],waiting:[],exhausted:[]};','plan={calm,resume:[],held:[],waiting:[],exhausted:[],terminal:[],traced:[]};')
edit(J,'  if(row.heldByWarden){plan.held.push(row.pid);continue;}\n','''  if(row.heldByWarden){plan.held.push(row.pid);continue;}
  if(row.traced){plan.traced.push(row.pid);continue;}
  if(row.terminal){plan.terminal.push(row.pid);continue;}
''')
edit(J,'sends SIGCONT to the processes of the user macOS (or anyone) stopped that the warden does not hold, with back-off per process, and answers one typed event per resumed, failed or exhausted process','sends SIGCONT to the processes of the user macOS (or anyone) stopped that the warden does not hold and that have neither a controlling terminal nor a tracer, with back-off per process, and answers one typed event per resumed, failed or exhausted process and one (`left`, once) per process it leaves stopped for its terminal or tracer')
edit(J,' for(const pid of plan.exhausted){',''' for(const pid of [...plan.terminal,...plan.traced]){const item=row(pid),key=`${pid}:${item.comm}`;if(state.reported[key]===undefined&&item.stoppedForMs>=policy.minimumStoppedSeconds*1000){state.reported[key]=nowMs;say("left",item.traced?"paused.traced":"paused.terminal",item,{seconds:Math.floor(item.stoppedForMs/1000)});}}
 for(const pid of plan.exhausted){''')
D=M+'🟨️.d.mts'
edit(D,'waiting: number[]; exhausted: number[] }>;','waiting: number[]; exhausted: number[]; terminal: number[]; traced: number[] }>;\n/** 🖥️ What the process table says about one stop. */\nexport function meshStopFlagsV1(platform: string, stat: string, tty: string): Readonly<{ terminal: boolean; traced: boolean }>;')
Z=M+'🧬️schema/🔣️.json'
edit(Z,'after `maximumAttempts` the process is reported as exhausted and left to the coordinator and the operators;','a process with a controlling terminal or a tracer is never signalled, only listed (`terminal`, `traced`) and said once, because somebody may have stopped it on purpose (Ctrl-Z, a debugger), and the verb `resume` with its pid still resumes it; the cost: an agent started from a terminal and paused by macOS under memory pressure is no longer woken automatically, and nothing read here tells the two apart; after `maximumAttempts` the process is reported as exhausted and left to the coordinator and the operators;')
t=open(T+Z,encoding='utf-8').read();a=t.index('Die Selbstheilung angehaltener Prozesse auf der Maschine selbst, ohne Koordinator.');b=a+len('Die Selbstheilung angehaltener Prozesse auf der Maschine selbst, ohne Koordinator.')
t=t[:b]+' Ein Prozess mit steuerndem Terminal oder Tracer bekommt nie ein Signal, er wird nur aufgeführt (`terminal`, `traced`) und einmal gemeldet, weil ihn jemand absichtlich angehalten haben kann (Strg-Z, Debugger); das Verb `resume` mit seiner PID setzt ihn weiterhin fort. Der Preis: Ein aus einem Terminal gestarteter Agent, den macOS wegen Speicherdrucks anhält, wird nicht mehr von selbst geweckt, und nichts hier Gelesenes unterscheidet die beiden Fälle.'+t[b:]
open(T+Z,'w',encoding='utf-8').write(t)
edit(Z,'    "paused.exhausted": {\n','''    "paused.terminal": {
     "en": "{name} (pid {pid}) has been stopped for {seconds} s and has a terminal, so somebody may have stopped it on purpose; it is left stopped. To resume it, use the verb resume with its pid.",
     "de": "{name} (pid {pid}) ist seit {seconds} s angehalten und hat ein Terminal, jemand kann ihn absichtlich angehalten haben; er bleibt angehalten. Fortsetzen mit dem Verb resume und seiner PID."
    },
    "paused.traced": {
     "en": "{name} (pid {pid}) has been stopped for {seconds} s under a debugger or tracer; it is left stopped. To resume it, use the verb resume with its pid.",
     "de": "{name} (pid {pid}) ist seit {seconds} s unter einem Debugger oder Tracer angehalten; er bleibt angehalten. Fortsetzen mit dem Verb resume und seiner PID."
    },
    "paused.exhausted": {
''')
R=M+'🦀️.rs'
edit(R,"the warden's processes are only reported, per process","the warden's processes, traced ones and those with a controlling terminal are only reported, per process")
edit(R,'/// 🛟️ The plan of the self-heal','''/// 🖥️ What the process table says about one stop, as `meshStopFlagsV1`.
pub fn stop_flags(platform: &str, stat: &str, tty: &str) -> Value {
    json!({"terminal": !["??", "?", "-", ""].contains(&tty), "traced": if platform == "macos" { stat.contains('X') } else { stat.starts_with('t') }})
}

/// 🛟️ The plan of the self-heal''')
edit(R,'    for row in case["stopped"].as_array().into_iter().flatten() {\n        let pid = row["pid"].as_i64().unwrap_or(0);\n        if row["heldByWarden"] == json!(true) { held.push(pid); continue; }\n','''    let (mut terminal, mut traced) = (Vec::new(), Vec::new());
    for row in case["stopped"].as_array().into_iter().flatten() {
        let pid = row["pid"].as_i64().unwrap_or(0);
        if row["heldByWarden"] == json!(true) { held.push(pid); continue; }
        if row["traced"] == json!(true) { traced.push(pid); continue; }
        if row["terminal"] == json!(true) { terminal.push(pid); continue; }
''')
edit(R,'"waiting": waiting, "exhausted": exhausted})','"waiting": waiting, "exhausted": exhausted, "terminal": terminal, "traced": traced})')
RT=M+'🧪️tests/🦀️.rs'
edit(RT,'assert_eq!(paused_plan(case, policy), case["expected"], "{}", case["name"]); }\n','''assert_eq!(paused_plan(case, policy), case["expected"], "{}", case["name"]); }
    for row in fixture["flags"].as_array().unwrap() {
        let text = |key: &str| row[key].as_str().unwrap();
        assert_eq!(stop_flags(text("platform"), text("stat"), text("tty")), json!({"terminal": row["terminal"], "traced": row["traced"]}), "{}", row["name"]);
    }
''')
P=M+'🧪️tests/🐍️oracle/🐍️.py'
edit(P,'def paused(case):\n','''def stop_flags(platform,stat,tty): return {"terminal":tty not in ("??","?","-",""),"traced":"X" in stat if platform=="macos" else stat[:1]=="t"}

def paused(case):
''')
edit(P,'out={"calm":calm,"resume":[],"held":[],"waiting":[],"exhausted":[]}','out={"calm":calm,"resume":[],"held":[],"waiting":[],"exhausted":[],"terminal":[],"traced":[]}')
edit(P,'        if row.get("heldByWarden"): out["held"].append(row["pid"]);continue\n','''        if row.get("heldByWarden"): out["held"].append(row["pid"]);continue
        if row.get("traced"): out["traced"].append(row["pid"]);continue
        if row.get("terminal"): out["terminal"].append(row["pid"]);continue
''')
edit(P,'for case in PAUSED["cases"]:','for row in PAUSED["flags"]: same(stop_flags(row["platform"],row["stat"],row["tty"]),{"terminal":row["terminal"],"traced":row["traced"]},"stop flags "+row["name"])\nfor case in PAUSED["cases"]:')
K=H+'🟨️.mjs'
edit(K,'paused=status.stopped.filter(row=>row.stoppedForMs>=mesh.resumeAfterSeconds*1000&&row.heldByWarden!==true);','paused=status.stopped.filter(row=>row.stoppedForMs>=mesh.resumeAfterSeconds*1000&&row.heldByWarden!==true&&!deliberate(row));')
edit(K,'/** 🎫️ The verdict on the lease of a peer','/** 🖥️ Whether somebody may have stopped a process on purpose (it has a controlling terminal or a tracer, `meshStopFlagsV1` of the mesh): the plan of the healer never resumes such a process. */\nconst deliberate=row=>row.terminal===true||row.traced===true;\n\n/** 🎫️ The verdict on the lease of a peer')
edit(K,'outcome:event.outcome==="resumed"?"done":"failed",','outcome:event.outcome==="resumed"?"done":event.outcome==="left"?"held":"failed",')
edit(H+'🦀️.rs','row["heldByWarden"] != json!(true)).collect();','row["heldByWarden"] != json!(true) && row["terminal"] != json!(true) && row["traced"] != json!(true)).collect();')
edit(H+'🧪️tests/🐍️oracle/🐍️.py','and not r.get("heldByWarden")]','and not r.get("heldByWarden") and not r.get("terminal") and not r.get("traced")]')
print('rule written')
