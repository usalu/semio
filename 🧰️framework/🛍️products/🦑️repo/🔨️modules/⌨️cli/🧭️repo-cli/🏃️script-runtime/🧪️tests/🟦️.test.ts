import {expect, test} from "bun:test";
import Ajv from "ajv";
import {copyFileSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {delimiter, dirname, join, relative, resolve} from "node:path";
import {fileURLToPath} from "node:url";
import fixtures from "./🔣️.json";
import processSchema from "../🧬️schema/📜️argv.json";
import schema from "../🧬️schema/🔣️.json";

const {warmAdmission: corpus, argv: processCase} = fixtures;
const probe = fileURLToPath(new URL("./📜️probe.ts", import.meta.url));
const root = resolve(dirname(probe), "../../../../../..", "../..");
const isolated = (gate: string) => ({
 ...process.env,
 SEMIO_WORKSPACE_ROOT: root,
 ...(process.platform === "win32" ? {} : {XDG_DATA_HOME: join(dirname(gate), "no-stage0")}),
});

test("warm dispatch vectors satisfy the language-neutral admission contract", () => {
 const ajv = new Ajv({strict: true});
 const validate = ajv.compile(schema);
 expect(validate(corpus), JSON.stringify(validate.errors)).toBe(true);
 expect(ajv.compile(processSchema)(processCase)).toBe(true);
 expect([...new Set(corpus.filter(row => row.admitted).map(row => row.platform))].sort()).toEqual(["darwin", "linux", "win32"]);
});

test.skipIf(!process.env.SEMIO_SCRIPT_GATE)("an isolated native gate preserves real Bun arguments, stdio and environment", () => {
 const gate = resolve(process.env.SEMIO_SCRIPT_GATE!);
 const {tail, stdin: input, marker, exitCode} = processCase;
 const parentPath = process.env.PATH ?? process.env.Path ?? "";
 const expectedPath = [dirname(process.execPath), dirname(gate), parentPath].filter((value, index, list) => value && list.indexOf(value) === index).join(delimiter);
 const base = {...isolated(gate), SEMIO_SCRIPT_PROBE: marker};
 const reference = spawnSync(process.execPath, ["--cwd", root, relative(root, probe), ...tail], {
  cwd: root, input, encoding: "utf8", timeout: 5000,
  env: {...base, PATH: expectedPath, BUN_RUNTIME_TRANSPILER_CACHE_PATH: "0"},
 });
 const aliasDirectory = process.platform === "win32" ? undefined : mkdtempSync(join(dirname(gate), "alias-"));
 const alias = aliasDirectory ? join(aliasDirectory, "repo") : gate;
 if (aliasDirectory) symlinkSync(gate, alias);
 const actual = (() => {
  try {
   return spawnSync(alias, ["--cwd=" + root, relative(root, probe), ...tail], {
    cwd: root, input, encoding: "utf8", timeout: 5000,
    env: {...base, PATH: parentPath, BUN_RUNTIME_TRANSPILER_CACHE_PATH: "overridden"},
   });
  } finally {
   if (aliasDirectory) rmSync(aliasDirectory, {recursive: true, force: true});
  }
 })();
 expect(reference.error).toBeUndefined();
 expect(actual.error).toBeUndefined();
 expect({status: actual.status, stdout: JSON.parse(actual.stdout), stderr: actual.stderr}).toEqual(
  {status: exitCode, stdout: JSON.parse(reference.stdout), stderr: reference.stderr},
 );
});

test.skipIf(!process.env.SEMIO_SCRIPT_GATE)("an isolated native gate opens the repository workspace entry", () => {
 const gate = resolve(process.env.SEMIO_SCRIPT_GATE!);
 const args = ["dev", "mcp", "stdio", "os", "--help"];
 const options = {cwd: root, encoding: "utf8", timeout: 5000, env: {...isolated(gate), LANG: "en_US.UTF-8"}} as const;
 const reference = spawnSync(process.execPath, [join(root, "📜️script.ts"), ...args], options);
 const actual = spawnSync(gate, args, options);
 expect(reference.error).toBeUndefined();
 expect(actual.error).toBeUndefined();
 expect(reference.status).toBe(0);
 expect({status: actual.status, stdout: actual.stdout, stderr: actual.stderr}).toEqual(
  {status: reference.status, stdout: reference.stdout, stderr: reference.stderr},
 );
});

test.skipIf(!process.env.SEMIO_SCRIPT_GATE || !process.env.SEMIO_SCRIPT_BACKEND)("cold launch delegates to the sibling provisioner", () => {
 const gate = resolve(process.env.SEMIO_SCRIPT_GATE!);
 const backend = resolve(process.env.SEMIO_SCRIPT_BACKEND!);
 const stage = mkdtempSync(join(dirname(gate), "cold-"));
 try {
  const script = relative(root, probe);
  const suffix = process.platform === "win32" ? ".exe" : "";
  const wrapped = join(stage, "repo" + suffix);
  copyFileSync(gate, wrapped);
  copyFileSync(backend, join(stage, "repo-build" + suffix));
  writeFileSync(join(stage, "package.json"), '{"workspaces":[]}');
  writeFileSync(join(stage, "📋️project.json"), "{}");
  const env = {...process.env, SEMIO_WORKSPACE_ROOT: stage, REPO_ROOT: stage};
  const options = {cwd: root, encoding: "utf8", timeout: 5000, env} as const;
  const reference = spawnSync(backend, [script], options);
  const actual = spawnSync(wrapped, [script], options);
  expect(reference.error).toBeUndefined();
  expect(actual.error).toBeUndefined();
  expect(reference.status).toBe(2);
  expect(reference.stderr).toInclude("The runtime registry");
  expect({status: actual.status, stdout: actual.stdout, stderr: actual.stderr}).toEqual(
   {status: reference.status, stdout: reference.stdout, stderr: reference.stderr},
  );
  if (process.platform !== "win32") {
   const coldRuntime = {
    ...options,
    env: {
     ...env, SEMIO_WORKSPACE_ROOT: root, REPO_ROOT: root, SEMIO_LANGUAGE: "en",
     SEMIO_MACHINE_STATE_DIRECTORY: "/dev/null", SEMIO_RUNTIME_CACHE: relative(root, join(stage, "c")),
     SEMIO_RUNTIME_MIRROR: "http://unreachable.invalid/mirror",
    },
   };
   const coldReference = spawnSync(backend, [script], coldRuntime);
   const coldActual = spawnSync(wrapped, [script], coldRuntime);
   expect(coldReference.error).toBeUndefined();
   expect(coldActual.error).toBeUndefined();
   expect(coldReference.status).toBe(2);
   expect(coldReference.stderr).toInclude("is refused");
   expect({status: coldActual.status, stdout: coldActual.stdout, stderr: coldActual.stderr}).toEqual(
    {status: coldReference.status, stdout: coldReference.stdout, stderr: coldReference.stderr},
   );
  }
 } finally {
  rmSync(stage, {recursive: true, force: true});
 }
});


test.skipIf(!process.env.SEMIO_SCRIPT_GATE)("an isolated native build tool completes its shared run record", () => {
 const gate = resolve(process.env.SEMIO_SCRIPT_GATE!);
 const env: NodeJS.ProcessEnv = {...isolated(gate), SEMIO_BUILD_SERVICE: "off", SEMIO_LANGUAGE: "en"};
 for (const key of ["SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TICKET_FOLDER"]) delete env[key];
 const body = 'console.log(JSON.stringify({version:Bun.version,run:process.env.SEMIO_RUN_DIRECTORY}))';
 const actual = spawnSync(gate, ["tools", "exec", "--light", "bun", "--", "-e", body], {
  cwd: root, encoding: "utf8", timeout: 5000, env,
 });
 expect(actual.error).toBeUndefined();
 expect(actual.status).toBe(0);
 const output = JSON.parse(actual.stdout);
 expect(output.version).toBe(Bun.version);
 expect(actual.stderr).toInclude(output.run);
 const expected = JSON.parse(readFileSync(join(output.run, "run.json"), "utf8"));
 expect(expected).toMatchObject({pid: actual.pid, state: "finished", exitCode: 0});
 expect(readFileSync(join(output.run, "output.log"), "utf8")).toInclude(actual.stdout);
});
