import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync, rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join, resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {canCancelDetachedRunV1, readDetachedRunValueV1} from "../🟦️.ts";
import {compileOutputProgressV1} from "../📶️progress/🟦️.ts";

test("detached run records agree with the independent schema validator", () => {
 const ajv = new Ajv({allowUnionTypes:true});
 const record = ajv.compile(schema);
 const progress = ajv.compile({definitions:schema.definitions, $ref:"#/definitions/Progress"});
 for (const row of [fixture.record, {...fixture.record, id:"../another-run"}, {...fixture.record, exitCode:-1}]) {
  expect(readDetachedRunValueV1(row) !== undefined).toBe(record(row));
 }
 for (const row of fixture.output) {
  const event = compileOutputProgressV1(row.line);
  expect<unknown>(event ?? null).toEqual(row.progress);
  if (event) expect(progress({...event, atMs:0})).toBe(true);
 }
});

test("only the owning agent and session can cancel without force", () => {
 for (const row of fixture.cancellation) {
  expect(canCancelDetachedRunV1(fixture.record.owner, row, row.force)).toBe(row.allowed);
 }
});

test("the public build door detaches, streams progress and refuses another agent", async () => {
 const scratch = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(),"runs-"));
 const door = resolve(import.meta.dir,"../../🚪️door/📜️script.ts");
 const environment = {
  ...process.env, SEMIO_LANGUAGE:"en", SEMIO_AGENT:"detached-fixture-owner", SEMIO_REPO_SEAL:"sealed",
  SEMIO_MACHINE_STATE_DIRECTORY:scratch, SEMIO_AGENT_SESSION_DIRECTORY:join(scratch,"sessions"),
  SEMIO_SCHEDULER_DIRECTORY:join(scratch,"scheduler"), SEMIO_HOST_CAPACITY_DIRECTORY:join(scratch,"capacity"),
  SEMIO_HOST_CAPACITY:"off", SEMIO_AGENT_SESSION:undefined, SEMIO_RUN_DIRECTORY:undefined,
 };
 const invoke = (args: string[], agent = environment.SEMIO_AGENT) => spawnSync(process.execPath,[door,...args],{
  env:{...environment,SEMIO_AGENT:agent}, encoding:"utf8", timeout:8000,
 });
 let id: string | undefined;
 try {
  const launch = invoke(["capacity","run","--detach","--json","--",process.execPath,"-e",
   'console.log("    Building [========>  ] 19/24: library");setTimeout(()=>{},20000)']);
  expect(launch.status,launch.stderr).toBe(0);
  const handle = (JSON.parse(launch.stdout) as {id:string}).id;
  id = handle;
  expect(invoke(["runs","kill",handle],"detached-fixture-peer").status).toBe(2);
  let log = "";
  for (let attempt = 0; attempt < 30 && !log.includes("19/24"); attempt++) {
   log = invoke(["runs","log",handle]).stdout;
   if (!log.includes("19/24")) await delay(100);
  }
  expect(log).toContain("19/24");
  expect(invoke(["runs","kill",handle]).status).toBe(0);
  const waited = invoke(["runs","wait",handle,"--json"]);
  expect(waited.status,waited.stderr).toBe(143);
  const rows = waited.stdout.trim().split("\n").map(line => JSON.parse(line));
  expect(rows[0]).toMatchObject({event:"progress",phase:"queue",id:handle});
  expect(rows).toContainEqual(expect.objectContaining({event:"progress",phase:"compile",completed:19,total:24}));
  expect(rows.at(-1)).toMatchObject({event:"exit",state:"cancelled",exitCode:143});
  id = undefined;
 } finally {
  if (id) {
   invoke(["runs","kill",id]);
   invoke(["runs","wait",id]);
  }
  rmSync(scratch,{recursive:true,force:true});
 }
}, 30000);
