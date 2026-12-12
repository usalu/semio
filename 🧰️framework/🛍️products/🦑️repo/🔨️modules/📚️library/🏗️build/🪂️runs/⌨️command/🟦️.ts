import {spawn} from "node:child_process";
import {createReadStream, closeSync, mkdirSync, openSync, readdirSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {currentAgentSessionV1, agentSessionAddressV1, agentSessionEnvironmentV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import {readProcessStartV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {runIdV1, runRandomV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
import {appendProgress} from "../📶️progress/🟦️.ts";
import {
 canCancelDetachedRunV1, DETACHED_START_TIMEOUT_MS_V1, detachedRunFilesV1, detachedRunLinesV1, detachedRunsDirectoryV1, isDetachedRunIdV1,
 projectDetachedRunV1, readDetachedRunRecordV1, writeDetachedRunRecordV1,
 type DetachedOwnerV1, type DetachedRunProgressRowV1, type DetachedRunRecordV1,
} from "../🟦️.ts";

const texts = {
 en: {
  usage:"Expected repo runs list|status|wait|log|kill [id]. See repo runs --help.",
  unknown:"Detached run not found",
  refused:"This run belongs to another agent or session. Use --force to cancel it.",
  cancel:"Cancellation requested",
  empty:"No detached runs on this machine.",
  startFailed:"Could not start the detached run. See its log.",
  runFailed:"Could not access the detached run.",
  "missing-command":"Capacity run requires a command after --.",
  queue:"Waiting in the queue", "graph-read":"Reading the build graph", compile:"Compiling", running:"Running",
  starting:"Starting", finished:"Finished", cancelled:"Cancelled", lost:"Supervisor lost",
 },
 de: {
  usage:"Erwartet: repo runs list|status|wait|log|kill [Kennung]. Siehe repo runs --help.",
  unknown:"Entkoppelter Lauf nicht gefunden",
  refused:"Dieser Lauf gehört einem anderen Agenten oder einer anderen Sitzung. Zum Abbruch --force verwenden.",
  cancel:"Abbruch angefordert",
  empty:"Keine entkoppelten Läufe auf diesem Rechner.",
  startFailed:"Der entkoppelte Lauf konnte nicht gestartet werden. Siehe Laufprotokoll.",
  runFailed:"Auf den entkoppelten Lauf konnte nicht zugegriffen werden.",
  "missing-command":"Capacity run benötigt nach -- einen Befehl.",
  queue:"Wartet in der Warteschlange", "graph-read":"Liest den Build-Graphen", compile:"Kompiliert", running:"Läuft",
  starting:"Startet", finished:"Beendet", cancelled:"Abgebrochen", lost:"Überwachungsprozess verloren",
 },
};

const language = (environment: NodeJS.ProcessEnv) => environment.SEMIO_LANGUAGE === "de" ? texts.de : texts.en;

function owner(root: string, environment: NodeJS.ProcessEnv) {
 const session = currentAgentSessionV1({worktree:root,environment});
 const birth = session.agent.origin === "default" ? readProcessStartV1(process.ppid) : undefined;
 const address = session.agent.origin === "default"
  ? `parent:${process.ppid}:${typeof birth === "number" ? birth : runRandomV1()}`
  : agentSessionAddressV1(session);
 return {identity:{agent:session.agent.id, session:address} satisfies DetachedOwnerV1, environment:agentSessionEnvironmentV1(session)};
}

/** 🪂️ Starts a supervisor with its own session and file descriptors, then returns its durable handle. */
export async function launchDetachedRunV1(
 root: string, command: DetachedRunRecordV1["command"], args: readonly string[], environment: NodeJS.ProcessEnv, write: (line: string) => void,
): Promise<number> {
 const text = language(environment), boundary = args.indexOf("--");
 const head = args.slice(0,boundary < 0 ? undefined : boundary), tail = boundary < 0 ? [] : args.slice(boundary);
 if (command === "capacity run" && tail.length < 2) {console.error(text["missing-command"]); return 2;}
 const claimant = owner(root,environment), startedAtMs = Date.now(), id = runIdV1(startedAtMs,process.pid,runRandomV1());
 const directory = join(detachedRunsDirectoryV1(root),id), files = detachedRunFilesV1(directory);
 const initial: DetachedRunRecordV1 = {version:1,id,owner:claimant.identity,command,startedAtMs,state:"starting",pid:null,processStartMs:null,finishedAtMs:null,exitCode:null};
 const home = join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
 try {
  mkdirSync(detachedRunsDirectoryV1(root),{recursive:true,mode:0o700});
  mkdirSync(directory,{mode:0o700});
  const fd = openSync(files.log,"ax",0o600);
  let failed = false;
  try {
   writeFileSync(files.progress,"",{flag:"wx",mode:0o600});
   appendProgress(files.progress,{phase:"queue",completed:null,total:null,detail:null});
   writeDetachedRunRecordV1(files.record,initial);
   const childArgs = head.filter(word => word !== "--detach" && word !== "--json");
   const child = spawn(process.execPath,[
    join(home,"🪂️runs/🛠️worker/📜️script.ts"),directory,join(home,"🚪️door/📜️script.ts"),...childArgs,...tail,
   ],{detached:true,windowsHide:true,stdio:["ignore",fd,fd],env:{...environment,...claimant.environment}});
   child.once("error",() => {failed = true;});
   child.once("exit",() => {failed = true;});
   child.unref();
  } finally { closeSync(fd); }
  for (;;) {
   const ready = readDetachedRunRecordV1(files.record);
   if (ready?.state === "lost") break;
   if (ready && ready.state !== "starting") {
    write(head.includes("--json") ? JSON.stringify({id}) : id);
    return 0;
   }
   if (failed) {
    writeDetachedRunRecordV1(files.record,{...initial,state:"lost",finishedAtMs:Date.now(),exitCode:1});
    break;
   }
   if (Date.now()-startedAtMs >= DETACHED_START_TIMEOUT_MS_V1) break;
   await delay(50);
  }
 } catch {}
 console.error(`${text.startFailed} ${files.log}`);
 return 1;
}

const progressRow = (line: string): DetachedRunProgressRowV1 | undefined => {
 try {return JSON.parse(line) as DetachedRunProgressRowV1;} catch {}
};

const statusLabel = (record: DetachedRunRecordV1, text: typeof texts.en) =>
 `${record.id}  ${text[record.state]}${record.exitCode === null ? "" : ` (${record.exitCode})`}`;

async function wait(
 files: ReturnType<typeof detachedRunFilesV1>, json: boolean, text: typeof texts.en, write: (line: string) => void,
): Promise<number> {
 const read = detachedRunLinesV1(files.progress);
 const onProgress = (line: string) => {
  const row = progressRow(line);
  if (row === undefined) return;
  if (json) write(JSON.stringify({event:"progress",id,...row}));
  else {
   const count = row.completed === null ? "" : row.total === null ? ` ${row.completed}` : ` ${row.completed}/${row.total}`;
   write(`${id}  ${text[row.phase]}${count}${row.detail ? ` · ${row.detail}` : ""}`);
  }
 };
 const id = files.directory.split(/[\\/]/u).at(-1)!;
 let nextProbe = 0;
 for (;;) {
  const current = readDetachedRunRecordV1(files.record);
  if (!current) throw Error(text.unknown);
  const probe = Date.now() >= nextProbe;
  const record = probe ? projectDetachedRunV1(current,files.record) : current;
  if (probe) nextProbe = Date.now()+1000;
  read(onProgress,record.exitCode !== null,record.exitCode === null ? 16 : Infinity);
  if (record.exitCode !== null) {
   write(json ? JSON.stringify({event:"exit",...record}) : statusLabel(record,text));
   return record.exitCode;
  }
  await delay(250);
 }
}

/** 🧭️ Reads detached runs and hands an authorized cancellation request to the owning supervisor. */
export async function runDetachedRunsCliV1(
 root: string, args: readonly string[], environment: NodeJS.ProcessEnv, write: (line: string) => void,
): Promise<number> {
 const text = language(environment), json = args.includes("--json"), force = args.includes("--force");
 const [command,id,...rest] = args.filter(word => word !== "--json" && word !== "--force");
 const directory = detachedRunsDirectoryV1(root);
 if (rest.length || force && command !== "kill" || json && command === "log" ||
     !(command === "list" && id === undefined || ["status","wait","log","kill"].includes(command ?? "") && id !== undefined)) {
  console.error(text.usage); return 2;
 }
 try {
  if (command === "list") {
   let entries: string[];
   try {entries = readdirSync(directory);} catch (error) {if ((error as NodeJS.ErrnoException).code !== "ENOENT") throw error; entries = [];}
   const records = entries.filter(isDetachedRunIdV1).sort().reverse().flatMap(name => {
    const file = detachedRunFilesV1(join(directory,name)).record, record = readDetachedRunRecordV1(file);
    return record?.id === name ? [projectDetachedRunV1(record,file)] : [];
   });
   if (json) write(JSON.stringify(records));
   else if (!records.length) write(text.empty);
   else for (const record of records) write(statusLabel(record,text)+"  "+record.command+"  "+record.owner.agent);
   return 0;
  }
  if (id === undefined || !isDetachedRunIdV1(id)) {console.error(text.unknown);return 2;}
  const files = detachedRunFilesV1(join(directory,id));
  const stored = readDetachedRunRecordV1(files.record);
  if (!stored || stored.id !== id) {console.error(`${text.unknown}: ${id}`);return 2;}
  if (command === "log") {
   for await (const chunk of createReadStream(files.log)) {
    if (!process.stdout.write(chunk)) await new Promise<void>(resolve => process.stdout.once("drain",resolve));
   }
   return 0;
  }
  if (command === "wait") return await wait(files,json,text,write);
  const record = projectDetachedRunV1(stored,files.record);
  if (command === "kill") {
   if (!force && !canCancelDetachedRunV1(record.owner,owner(root,environment).identity,false)) {console.error(text.refused);return 2;}
   if (record.exitCode === null) {
    try {writeFileSync(files.cancel,"",{flag:"wx",mode:0o600});}
    catch (error) {if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;}
    write(json ? JSON.stringify({id,cancellationRequested:true}) : `${text.cancel}: ${id}`);
    return 0;
   }
  }
  let progress: DetachedRunProgressRowV1 | undefined;
  detachedRunLinesV1(files.progress)(line => {progress = progressRow(line) ?? progress;},true,Infinity);
  write(json ? JSON.stringify({...record,progress:progress ?? null}) : statusLabel(record,text)+(progress && record.exitCode === null ? "  "+text[progress.phase] : ""));
  return 0;
 } catch {
  console.error(text.runFailed);
  return 1;
 }
}
