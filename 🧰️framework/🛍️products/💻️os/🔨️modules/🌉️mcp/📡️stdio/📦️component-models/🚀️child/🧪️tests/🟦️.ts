import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import diagnostic from "../🧬️schema/🔣️.json" with {type:"json"};
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { buildMcpComponentModelV1, mcpComponentProjectV1 } from "../🟦️.ts";
import corpus from "./🔣️.json";

const workspace = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "semio-model-child-"));
for (const row of corpus.builds) {
  mkdirSync(join(workspace, row.cratePath), { recursive: true });
  writeFileSync(join(workspace, row.cratePath, "Cargo.toml"), `[package]\nname = "${row.packageName}"\nversion = "0.1.0"\n`);
}

for (const mode of corpus.modes) for (const row of corpus.builds) {
  test(`model build child (${mode}): ${row.name}`, async () => {
    const seen: { args?: readonly string[]; cwd?: string; signal?: AbortSignal; environment?: NodeJS.ProcessEnv } = {};
    const progress: string[] = [];
    const abort = new AbortController(), environment = { ...corpus.grant, ...corpus.parentEnvironment, CARGO_NET_OFFLINE: "true", KEEP: "1" };
    const run = async (cwd: string, args: readonly string[], log: (line: string) => void, signal?: AbortSignal, env?: NodeJS.ProcessEnv) => {
      Object.assign(seen, { args, cwd, signal, environment: env });
      row.lines.forEach(log);
      return row.status;
    };
    const build = buildMcpComponentModelV1(workspace, row, mode, line => progress.push(line), abort.signal, environment, run);
    if (row.rejects === null) await build; else await expect(build).rejects.toThrow(row.rejects);
    expect(seen).toEqual({ args: ["run", `${row.packageName}:${corpus.target}:${mode}`, "--output=stream"], cwd: workspace, signal: abort.signal, environment: { SEMIO_BUILD_MODE: mode, CARGO_NET_OFFLINE: "true", KEEP: "1" } });
    expect(progress.slice(1)).toEqual(row.lines);
    expect(progress[0]).toContain(`${row.packageName}:${corpus.target}:${mode}`);
  });
}

test("model build child: a stopped launcher never spawns and the project comes from the Cargo package", async () => {
  const abort = new AbortController();
  abort.abort(Error("stop"));
  let ran = false;
  const row = corpus.builds[0]!;
  await expect(buildMcpComponentModelV1(workspace, row, "prototype", () => {}, abort.signal, {}, async () => { ran = true; return 0; })).rejects.toThrow("stop");
  expect(ran).toBe(false);
  expect(mcpComponentProjectV1(workspace, row.cratePath)).toBe(row.packageName);
  expect(() => mcpComponentProjectV1(workspace, "missing")).toThrow();
});

test("model build child: an unknown mode never spawns", async () => {
  let ran = false;
  await expect(buildMcpComponentModelV1(workspace, corpus.builds[0]!, corpus.unknownMode, () => {}, new AbortController().signal, {}, async () => { ran = true; return 0; })).rejects.toThrow();
  expect(ran).toBe(false);
});

test("model build child: the launcher builds in a child, never in its own process", async () => {
  const text = await Bun.file(new URL("../../../../🟦️.ts", import.meta.url)).text();
  expect(text).toContain("buildMcpComponentModelV1(repoRoot,selected,mode,progress,signal,childEnvironment)");
  expect(text).not.toContain("withMcpBuildCapacityV1");
  expect(text).not.toContain("withContainedScriptInvocationV1");
});

process.on("exit", () => rmSync(workspace, { recursive: true, force: true }));


test("model child uses the observed publisher when the live checkout changes package name", async () => {
  const row = corpus.builds[0]!, { packageName, selected } = corpus.changedCheckout;
  const manifest = join(workspace, row.cratePath, "Cargo.toml"), prior = await Bun.file(manifest).text();
  let target: string | undefined;
  try {
    writeFileSync(manifest, `[package]\nname = "${packageName}"\n`);
    expect(mcpComponentProjectV1(workspace, row.cratePath)).toBe(packageName);
    await buildMcpComponentModelV1(workspace, row, "release", () => {}, new AbortController().signal, {}, async (_cwd, args) => { target = args[1]; return 0; });
    using db = new Database(":memory:");
    expect(db.query("select ?1 || ':' || ?2 || ':release' as target").get(selected, corpus.target)).toEqual({ target });
  } finally { writeFileSync(manifest, prior); }
});

test("model child bounds a Unicode progress line and its failure tail",async()=>{
 const row=corpus.builds[0]!,lines:string[]=[],db=new Database(":memory:");
 try{let failure="";try{await buildMcpComponentModelV1(workspace,row,"prototype",line=>lines.push(line),new AbortController().signal,{},async(_cwd,_args,log)=>{log(corpus.oversizedLine.text.repeat(corpus.oversizedLine.repeat));return corpus.oversizedLine.status;});}catch(error){failure=String(error);}
 const line=lines[1]!,oracle=db.query("select length(cast(?1 as blob)) <= ?2 as bounded").get(line,diagnostic.const.maximumLineBytes) as {bounded:number};expect(oracle.bounded).toBe(1);expect(line.endsWith(diagnostic.const.truncationMarker)).toBe(true);expect(line).not.toContain("�");expect(failure).toContain(line);expect(Buffer.byteLength(failure)).toBeLessThan(diagnostic.const.maximumLineBytes+512);
 }finally{db.close();}
});
