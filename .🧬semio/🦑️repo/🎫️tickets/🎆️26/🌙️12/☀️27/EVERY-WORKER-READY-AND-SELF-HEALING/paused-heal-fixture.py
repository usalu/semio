"""⏸️ Starts paused-heal-leaves-deliberate-stops-stage from live (refuses an existing stage) and writes its fixture cases and tests, no rule yet. Never touches live."""
import hashlib,json,os
S=os.path.expanduser('~/.local/share/semio/paused-heal-leaves-deliberate-stops-stage');B='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/'
M,H=B+'🕸️mesh/',B+'🚑️healer/'
assert not os.path.exists(S),'stage exists'
bases={}
for p in [M+n for n in ['🟨️.mjs','🟨️.d.mts','🧬️schema/🔣️.json','🦀️.rs','🧪️tests/🛟️paused.test.ts','🧪️tests/🧫️fixtures/🛟️paused.json','🧪️tests/🐍️oracle/🐍️.py','🧪️tests/🦀️.rs']]+[H+n for n in ['🟨️.mjs','🦀️.rs','🧪️tests/🧫️fixtures/🔣️.json','🧪️tests/🐍️oracle/🐍️.py']]:
    b=open(p,'rb').read();bases[p]=hashlib.sha256(b).hexdigest()
    for d in ('tree/','base/'):
        f=S+'/'+d+p;os.makedirs(os.path.dirname(f),exist_ok=True);open(f,'wb').write(b)
json.dump({'version':1,'id':'paused-heal-leaves-deliberate-stops-stage','lane':'agent','title':'PREPARED, lands only after the user says yes: the automatic heals leave a stopped process with a terminal or a tracer alone and list it','after':[],'bases':bases,'deletes':[]},open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
T=S+'/tree/'
def edit(p,old,new,count=1):
    t=open(T+p,encoding='utf-8').read();assert t.count(old)==count,(p[-40:],old[:80],t.count(old));open(T+p,'w',encoding='utf-8').write(t.replace(old,new))
F=M+'🧪️tests/🧫️fixtures/🛟️paused.json';d=json.load(open(T+F,encoding='utf-8'))
for c in d['cases']: c['expected'].update(terminal=[],traced=[])
NOW=1800000000000
def row(pid,comm,ms,**flags):return {'pid':pid,'ppid':1,'comm':comm,'stoppedForMs':ms,'heldByWarden':False,**flags}
def case(name,pressure,stopped,attempts,resume=(),held=(),waiting=(),exhausted=(),terminal=(),traced=()):
    return {'name':name,'nowMs':NOW,'pressure':pressure,'calmSinceMs':NOW-25000 if pressure!='critical' else None,'stopped':stopped,'attempts':attempts,'expected':{'calm':pressure!='critical','resume':list(resume),'held':list(held),'waiting':list(waiting),'exhausted':list(exhausted),'terminal':list(terminal),'traced':list(traced)}}
d['cases']+=[
 case('a stopped process with a controlling terminal or a tracer is listed and left, one without both is resumed','normal',[row(201,'vim',120000,terminal=True),row(202,'node',120000,traced=True),row(203,'Codex',120000)],{},resume=[203],terminal=[201],traced=[202]),
 case('a traced process with a terminal counts as traced, a warden hold comes first','normal',[row(204,'cargo',120000,terminal=True,traced=True),{**row(205,'rustc',120000,terminal=True),'heldByWarden':True}],{},held=[205],traced=[204]),
 case('a fresh stop with a terminal is listed at once and never counted as an attempt, at any pressure and after any attempts','critical',[row(206,'zsh',1000,terminal=True),row(207,'lldb-target',900000,traced=True)],{'207:lldb-target':{'count':8,'atMs':NOW-1}},terminal=[206],traced=[207])]
def flag(name,platform,stat,tty,terminal,traced):return {'name':name,'platform':platform,'stat':stat,'tty':tty,'terminal':terminal,'traced':traced}
d['flags']=[flag('macos no terminal','macos','Ts','??',False,False),flag('macos under a terminal','macos','T+','ttys002',True,False),flag('macos traced without terminal','macos','TXs','??',False,True),flag('macos traced under a terminal','macos','TX+','ttys000',True,True),flag('linux no terminal','linux','T','?',False,False),flag('linux under a terminal','linux','T+','pts/3',True,False),flag('linux tracing stop','linux','t','?',False,True),flag('linux tracing stop under a terminal','linux','tl+','pts/0',True,True)]
open(T+F,'w',encoding='utf-8').write(json.dumps(d,ensure_ascii=False,indent=1)+'\n')
Z=M+'🧬️schema/🔣️.json'
edit(Z,'''         "waiting",
         "exhausted"
        ],''','''         "waiting",
         "exhausted",
         "terminal",
         "traced"
        ],''')
edit(Z,'''         "exhausted": {
          "type": "array",
          "items": {
           "type": "integer"
          }
         }
        }''','''         "exhausted": {
          "type": "array",
          "items": {
           "type": "integer"
          }
         },
         "terminal": {
          "type": "array",
          "items": {
           "type": "integer"
          }
         },
         "traced": {
          "type": "array",
          "items": {
           "type": "integer"
          }
         }
        }''')
t=open(T+Z,encoding='utf-8').read();a=t.index('  "PausedFixture": {');i=t.index('"required": [',a);j=t.index(']',i)
assert '"cases"' in t[i:j]
t=t[:i]+t[i:j].replace('"cases"','"cases",\n    "flags"')+t[j:]
k=t.index('"properties": {',j)+len('"properties": {')
t=t[:k]+'''
    "flags": {"description": "EN: What the process table says about one stop (`meshStopFlagsV1`): a controlling terminal, a tracer. DE: Was die Prozesstabelle über einen Halt sagt: ein steuerndes Terminal, ein Tracer.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["name", "platform", "stat", "tty", "terminal", "traced"], "properties": {"name": {"type": "string"}, "platform": {"$ref": "#/definitions/Platform"}, "stat": {"type": "string"}, "tty": {"type": "string"}, "terminal": {"type": "boolean"}, "traced": {"type": "boolean"}}}},'''+t[k:]
open(T+Z,'w',encoding='utf-8').write(t)
edit(Z,'''     "type": "boolean"
    }
   }
  },
  "BootStatus": {''','''     "type": "boolean"
    },
    "terminal": {
     "description": "EN: Present and true when the stopped process has a controlling terminal (somebody may have stopped it with Ctrl-Z); the automatic heals leave it stopped, the verb `resume` with its pid resumes it. DE: Vorhanden und wahr, wenn der angehaltene Prozess ein steuerndes Terminal hat (jemand kann ihn mit Strg-Z angehalten haben); die automatische Heilung lässt ihn angehalten, das Verb `resume` mit seiner PID setzt ihn fort.",
     "type": "boolean"
    },
    "traced": {
     "description": "EN: Present and true when a debugger or tracer holds the process (macOS `X`, Linux state `t`); left like a process with a terminal. DE: Vorhanden und wahr, wenn ein Debugger oder Tracer den Prozess hält (macOS `X`, Linux-Zustand `t`); wird wie ein Prozess mit Terminal behandelt.",
     "type": "boolean"
    }
   }
  },
  "BootStatus": {''')
U=M+'🧪️tests/🛟️paused.test.ts'
edit(U,'import {compileJsonSchemaSubset}','import * as mesh from "../🟨️.mjs";\nimport {compileJsonSchemaSubset}')
t=open(T+U,encoding='utf-8').read().rstrip('\n')
open(T+U,'w',encoding='utf-8').write(t+'''

test("the process table flags of a stop give the cases of the fixture",()=>{
 for(const row of fixture.flags)expect([row.name,(mesh as any).meshStopFlagsV1(row.platform,row.stat,row.tty)]).toEqual([row.name,{terminal:row.terminal,traced:row.traced}]);
});

test("the self-heal never signals a process with a terminal or a tracer and says so once per process in both languages",()=>{
 const directory=temporary(),sent:number[]=[],stopped=[{pid:21,ppid:1,comm:"vim",stoppedForMs:60_000,heldByWarden:false,terminal:true},{pid:22,ppid:1,comm:"node",stoppedForMs:60_000,heldByWarden:false,traced:true},{pid:23,ppid:1,comm:"zsh",stoppedForMs:1_000,heldByWarden:false,terminal:true}];
 const state:Record<string,unknown>={calmSinceMs:0},heal=(nowMs:number)=>meshPausedHealV1(directory,state,{nowMs,platform:"macos",census:()=>({stopped,zombies:[]}),pressure:()=>"normal",kill:(pid:number)=>{sent.push(pid);return true;}});
 const first=heal(1_000_000);
 expect(sent).toEqual([]);
 expect(first.events.map(event=>[event.outcome,event.pid,event.notice.key])).toEqual([["left",21,"paused.terminal"],["left",22,"paused.traced"]]);
 for(const event of first.events){expect(event.notice.en).toContain("resume");expect(event.notice.de).toContain("resume");}
 expect(heal(1_100_000).events).toEqual([]);expect(sent).toEqual([]);
});

/** 🖥️ A `sleep` of this test under its own pseudo terminal, stopped; it ends with the helper's input. */
const stoppedUnderTerminal="import os,signal,subprocess,sys,time,fcntl,termios\\nm,s=os.openpty()\\ndef own():\\n os.setsid();fcntl.ioctl(0,termios.TIOCSCTTY,0)\\np=subprocess.Popen(['/bin/sleep','300'],stdin=s,stdout=s,stderr=s,preexec_fn=own);time.sleep(0.2);p.send_signal(signal.SIGSTOP);print(p.pid,flush=True)\\nsys.stdin.read();p.send_signal(signal.SIGCONT);p.kill();p.wait()\\n";

test.skipIf(!posix)("a real stopped sleep under a terminal is flagged and left by the plan, and the verb resume with its pid resumes it",async()=>{
 const directory=temporary(),environment={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:temporary()},helper=spawn("python3",["-I","-c",stoppedUnderTerminal],{stdio:["pipe","pipe","inherit"]});
 try{
  const pid=Number(await new Promise<string>(done=>helper.stdout!.once("data",chunk=>done(String(chunk)))));
  for(let attempt=0;attempt<60&&!state(pid).startsWith("T");attempt++)await sleep(50);
  const row=meshProcessCensusV1(directory,Date.now(),platform,environment).stopped.find((item:{pid:number})=>item.pid===pid)!;
  expect(row).toMatchObject({comm:"sleep",terminal:true});expect("traced" in row).toBe(false);
  const plan=meshPausedPlanV1({nowMs:100_000,pressure:"normal",calmSinceMs:0,stopped:[{...row,stoppedForMs:60_000}],attempts:{}});
  expect([plan.resume,plan.terminal]).toEqual([[],[pid]]);
  expect(meshResumeV1(directory,[pid],platform,meshPolicyV1,environment,(target:number,signal:string)=>process.kill(target,signal)).resumed).toEqual([{pid,comm:"sleep"}]);
  await sleep(100);expect(state(pid)).not.toMatch(/^T/u);
 }finally{helper.stdin!.end();await new Promise(done=>helper.once("close",done));}
});
''')
V=H+'🧪️tests/🧫️fixtures/🔣️.json';d=json.load(open(T+V,encoding='utf-8'))
base=next(c for c in d['plan'] if any(s['action']=='resume-agents' for s in c['expected']))
def heal(name,rows,pids,names):
    c=json.loads(json.dumps(base));c['name']=name;target=c['targets'][0];c['targets']=[target];c['history']={};target['status']['stopped']=rows
    step=next(s for s in base['expected'] if s['action']=='resume-agents');e=json.loads(json.dumps(step));e['peer']=target['origin']
    e['args']=[str(p) for p in pids];e['reason']['params'].update(peer=target['origin'],count=str(len(pids)),names=names);c['expected']=[e] if pids else [];return c
def stop(pid,comm,**flags):return {'pid':pid,'ppid':1,'comm':comm,'stoppedForMs':600000,'heldByWarden':False,**flags}
at=d['plan'].index(base)+1
d['plan'][at:at]=[heal('the healer resumes only the stopped processes without a terminal and without a tracer',[stop(31,'vim',terminal=True),stop(32,'node',traced=True),stop(33,'claude')],[33],'claude'),
 heal('the healer leaves a peer whose stops are all deliberate',[stop(34,'claude',terminal=True),stop(35,'bun',traced=True)],[],'')]
open(T+V,'w',encoding='utf-8').write(json.dumps(d,ensure_ascii=False,indent=1))
print('stage and fixtures written')
