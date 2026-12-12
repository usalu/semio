import {spawn} from "node:child_process";
import {appendFileSync, closeSync, existsSync, openSync} from "node:fs";
import {join} from "node:path";
import {processIdentityOfV1} from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {terminateOwnedChildTreeGracefullyV1} from "../../../../../../../🔨️modules/🏃️process/🪓️termination/🟦️.ts";
import {DETACHED_START_TIMEOUT_MS_V1, detachedRunFilesV1, detachedRunLinesV1, readDetachedRunRecordV1, writeDetachedRunRecordV1} from "../🟦️.ts";
import {appendProgress, compileOutputProgressV1, DETACHED_PROGRESS_FILE_V1} from "../📶️progress/🟦️.ts";

const [directory, door, ...args] = process.argv.slice(2);
if (!directory || !door || !args.length) process.exit(2);

const files = detachedRunFilesV1(directory);
const initial = readDetachedRunRecordV1(files.record);
if (!initial || initial.state !== "starting") process.exit(2);

const record = {...initial, state:"running" as const, pid:process.pid, processStartMs:processIdentityOfV1(process.pid)?.startMs ?? null};
const readOutput = detachedRunLinesV1(files.log, /[\r\n]/u);
let previous = "";
const observe = (line: string) => {
 const progress = compileOutputProgressV1(line);
 if (!progress) return;
 const key = JSON.stringify(progress);
 if (key !== previous) appendProgress(files.progress, progress);
 previous = key;
};

let exitCode = 1, stopping: Promise<void> | undefined;
try {
 const environment: NodeJS.ProcessEnv = {...process.env, [DETACHED_PROGRESS_FILE_V1]:files.progress};
 for (const name of ["SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_LEASE_OWNER","SEMIO_SCHEDULED_JOB",
  "SEMIO_SCRIPT_PROCESS_OWNER","SEMIO_SCRIPT_PROCESS_INVOCATION","SEMIO_SCRIPT_CAPABILITIES",
  "SEMIO_HOST_CAPACITY_GRANT","SEMIO_HOST_CAPACITY_PLAN","SEMIO_BUILD_INVOCATION_PID","SEMIO_BUILD_INVOCATION_PIDS"])
  delete environment[name];
 if (Date.now()-record.startedAtMs >= DETACHED_START_TIMEOUT_MS_V1) {
  writeDetachedRunRecordV1(files.record,{...record,state:"lost",finishedAtMs:Date.now(),exitCode:1});
  process.exit(1);
 }
 const log = openSync(files.log, "a");
 const child = (() => {
  try { return spawn(process.execPath, [door, ...args], {env:environment, stdio:["ignore",log,log], windowsHide:true}); }
  finally { closeSync(log); }
 })();
 const stop = (): void => {
  if (child.exitCode === null && child.signalCode === null)
   stopping ??= terminateOwnedChildTreeGracefullyV1(child, {initialSignal:"SIGTERM"});
 };
 const completion = new Promise<number>((resolve,reject) => {
  child.once("error",reject);
  child.once("exit",(code,signal) => resolve(code ?? (signal === "SIGINT" ? 130 : 143)));
 });
 process.on("SIGTERM",stop);
 process.on("SIGINT",stop);
 const poll = setInterval(() => {
  if (existsSync(files.cancel)) stop();
  try { readOutput(observe); } catch {}
 },250);
 try {
  writeDetachedRunRecordV1(files.record,record);
  if (existsSync(files.cancel)) stop();
  exitCode = await completion;
 } catch (error) {
  stop();
  await completion.catch(() => undefined);
  throw error;
 } finally {
  clearInterval(poll);
  await stopping;
  process.off("SIGTERM",stop);
  process.off("SIGINT",stop);
 }
} catch (error) {
 const detail = error instanceof Error ? error.message : String(error);
 appendFileSync(files.log, `Could not execute the detached run / Der entkoppelte Lauf konnte nicht ausgeführt werden: ${detail}\n`);
} finally {
 try { readOutput(observe, true, Infinity); } finally {
  writeDetachedRunRecordV1(files.record,{...record,state:stopping ? "cancelled" : "finished",exitCode:stopping ? 143 : exitCode,finishedAtMs:Date.now()});
 }
}
