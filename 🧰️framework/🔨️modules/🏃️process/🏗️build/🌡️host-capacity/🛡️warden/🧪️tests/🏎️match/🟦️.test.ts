/** 🏎️ Contract: the classification of a command line is a pure function of the command line, the pattern tables and the workspace roots, equal to what an independent Python oracle (`re`, code points) decides from the same schema, and the loop never repeats it for a command line it has seen: the verdicts are remembered while a process of the command line lives. The cuts of the tree and of the owner label equal the oracle too.
 * @see ./🐍️.py
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {classifyWardenSubjectsV1,hostWardenMatchEvaluationsV1,HOST_WARDEN_TABLES_V1,shortenWardenBunRuntimeV1,unadmittedWardenRootsV1,wardenOwnerLabelV1,wardenTreeV1,type HostWardenRowV1} from "../../🟦️.ts";
import {TEST_WARDEN_DOORS_V1} from "../🎛️policy/🟦️.ts";
import sample from "./🔣️.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url)),schema=fileURLToPath(new URL("../../🧬️schema/🔣️.json",import.meta.url));
const model=<T>(mode:string):T[]=>{const done=Bun.spawnSync([python,"-I",oracle,mode,schema],{stdin:new TextEncoder().encode(JSON.stringify(sample))});if(done.exitCode!==0)throw Error(done.stderr.toString());return JSON.parse(done.stdout.toString());};
const rowOf=(pid:number,command:string):HostWardenRowV1=>({pid,parent:1,group:1,memoryKilobytes:2048,stopped:false,elapsedSeconds:90,start:`s${pid}`,command});
const init:HostWardenRowV1={pid:1,parent:0,group:1,memoryKilobytes:1024,stopped:false,elapsedSeconds:9000,start:"s1",command:"/sbin/init"};
const table=sample.commands.map((command,index)=>rowOf(100+index,command));
const kindsOf=(rows:readonly HostWardenRowV1[],tables=HOST_WARDEN_TABLES_V1):(string|null)[]=>{
 const byPid=new Map(classifyWardenSubjectsV1([init,...rows],tables,{workspaces:[sample.workspace]}).map(subject=>[subject.pid,subject.kind] as const));
 return rows.map(row=>byPid.get(row.pid)??null);
};

test("the classification of every command line equals the independent oracle, emoji paths and long lines included",()=>{
 const expected=model<string|null>("kinds"),ours=kindsOf(table);
 expect(ours).toEqual(expected);
 expect(new Set(expected.filter(Boolean)).size,"the corpus covers many kinds").toBeGreaterThanOrEqual(10);
 expect(expected.includes(null),"the corpus holds command lines that are no subject").toBe(true);
});

test("runtime tools are the executable program, not a later wrapper argument",()=>{
 const rows=sample.runtimeCases.map((item,index)=>rowOf(1000+index,item.command));
 const expected=sample.runtimeCases.map(item=>item.kind);
 expect(model<string|null>("runtime")).toEqual(expected);
 expect(kindsOf(rows)).toEqual(expected);
});

test("the repo launcher remains a root while its actual child is classified",()=>{
 const launcher={...rowOf(1100,sample.runtimeCases[0]!.command),parent:1};
 const child={...rowOf(1101,"/usr/bin/node /work/semio/node_modules/vite/bin/vite.js --host"),parent:1100};
 expect(classifyWardenSubjectsV1([init,launcher,child],HOST_WARDEN_TABLES_V1,{workspaces:[sample.workspace]}).map(subject=>[subject.pid,subject.kind])).toEqual([[1101,"vite"]]);
});

test("a command line is judged once: the second classification of the same table evaluates nothing",()=>{
 const tables={...HOST_WARDEN_TABLES_V1};
 const first=hostWardenMatchEvaluationsV1();
 const kinds=kindsOf(table,tables),afterFirst=hostWardenMatchEvaluationsV1();
 expect(afterFirst-first).toBeGreaterThan(0);
 expect(kindsOf(table,tables)).toEqual(kinds);
 expect(hostWardenMatchEvaluationsV1()).toBe(afterFirst);
 const extra=[...table,rowOf(900,`${sample.workspace}/.cache/b/t/m/bun/h0/bun test other.test.ts`)];
 const widened=kindsOf(extra,tables),afterWider=hostWardenMatchEvaluationsV1();
 expect(widened.slice(0,table.length)).toEqual(kinds);
 expect(widened.at(-1)).toBe("test");
 expect(afterWider-afterFirst,"only the new command line is judged").toBeLessThanOrEqual(4);
});

test("the verdicts of command lines that left the table are dropped and judged again when they return",()=>{
 const tables={...HOST_WARDEN_TABLES_V1},many=Array.from({length:600},(_,index)=>rowOf(2000+index,`${sample.workspace}/.cache/b/t/m/bun/h0/bun test case${index}.test.ts`));
 kindsOf(many,tables);
 const full=hostWardenMatchEvaluationsV1();
 kindsOf(many,tables);
 expect(hostWardenMatchEvaluationsV1()).toBe(full);
 kindsOf([many[0]!],tables);
 const afterSmall=hostWardenMatchEvaluationsV1();
 kindsOf(many,tables);
 expect(hostWardenMatchEvaluationsV1()-afterSmall,"the 599 dropped command lines are judged again").toBeGreaterThanOrEqual(599);
});

test("another workspace set is another judgement",()=>{
 const tables={...HOST_WARDEN_TABLES_V1},row=rowOf(77,"rustc --crate-name q /other/ws/src/lib.rs"),subjects=(workspaces:readonly string[])=>classifyWardenSubjectsV1([init,row],tables,{workspaces}).map(subject=>subject.kind);
 expect(subjects(["/work/semio"])).toEqual([]);
 expect(subjects(["/other/ws"])).toEqual(["local-unit"]);
 expect(subjects(["/work/semio"])).toEqual([]);
});

test("the runtime cut of the tree equals the oracle in one linear pass",()=>{
 const expected=model<string>("cuts");
 expect(sample.cuts.map(shortenWardenBunRuntimeV1)).toEqual(expected);
});

test("the tree of the state shortens long command lines after it chose its rows and never reads past the scan limit",()=>{
 const rows=[init,...[1,2,3].map(index=>({...rowOf(10+index,`${sample.workspace}/x/runtimes/bun/ab/bun ${"🧰️ ".repeat(5000)}`),cpuSeconds:index}))];
 const tree=wardenTreeV1(rows,[sample.workspace],2);
 expect(tree.map(row=>row.pid)).toEqual([13,12]);
 expect(tree.every(row=>row.command.startsWith("bun ")&&row.command.length<=240)).toBe(true);
});

test("the owner label equals the oracle by code points",()=>{
 expect(sample.labels.map(item=>wardenOwnerLabelV1(item.command,item.prefixes))).toEqual(model<string>("labels"));
});

test("the incident tree of 2026-12-10: an agent's direct script below the repository runtime is an unadmitted script subject, the agent app, its shell, the launcher and the reaper are not",()=>{
 const bun="/Users/x/Library/Caches/semio/runtimes/bun/ab/bun",rows:HostWardenRowV1[]=[init,
  {...rowOf(10,"/Applications/Claude.app/Contents/MacOS/Claude"),parent:1},
  {...rowOf(11,"/bin/zsh -c source /Users/x/.claude/shell-snapshots/s.sh && eval 'bun r3-validate.ts'"),parent:10},
  {...rowOf(12,`${bun} r3-validate.ts --file ${sample.workspace}/a.json --volumes`),parent:11,memoryKilobytes:1032192,elapsedSeconds:59},
  {...rowOf(13,`${bun} ${sample.workspace}/🧰️framework/🔨️modules/🏃️process/🪓️termination/🧹️reaper/📜️script.ts 12`),parent:12},
  {...rowOf(20,`${bun} ${sample.workspace}/script.ts repo capacity run -- bun x.ts`),parent:11},
 ];
 const subjects=classifyWardenSubjectsV1(rows,HOST_WARDEN_TABLES_V1,{workspaces:[sample.workspace]});
 expect(subjects.map(subject=>[subject.pid,subject.kind,subject.admission,subject.canSuspend,subject.signal])).toEqual([[12,"script",512,false,"SIGTERM"]]);
 expect(subjects[0]!.megabytes,"the reaper below the script is counted in its tree").toBe(1010);
 expect(unadmittedWardenRootsV1(rows,subjects,[],undefined,TEST_WARDEN_DOORS_V1).map(subject=>subject.pid)).toEqual([12]);
 expect(unadmittedWardenRootsV1(rows,subjects,[{pid:11}],undefined,TEST_WARDEN_DOORS_V1).map(subject=>subject.pid),"a script below a granted ancestor is covered by its grant").toEqual([]);
});
