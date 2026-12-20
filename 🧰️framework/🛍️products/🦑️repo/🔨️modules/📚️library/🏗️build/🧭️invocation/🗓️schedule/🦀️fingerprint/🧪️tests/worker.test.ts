import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { sha256 } from "@noble/hashes/sha2.js";
import { cargoFingerprintV1, planScheduledCargoV1 } from "../../🟦️.ts";
import { cargoFingerprintInWorkerV1, cargoPlanInWorkerV1 } from "../🟦️.ts";
import fixture from "./worker.json" with { type: "json" };

async function startupModules(entry: string): Promise<Set<string>> {
  const pending = [entry], seen = new Set<string>(), transpiler = new Bun.Transpiler({ loader: "ts" });
  while (pending.length) {
    const path = pending.pop()!;
    if (seen.has(path)) continue;
    seen.add(path);
    for (const dependency of transpiler.scanImports(await Bun.file(path).text())) {
      if (dependency.kind === "import-statement" && dependency.path.startsWith(".") && /\.(?:[cm]?[jt]s)$/u.test(dependency.path)) {
        pending.push(resolve(dirname(path), dependency.path));
      }
    }
  }
  return seen;
}

test("fingerprinting does not eagerly load modules used only to schedule Cargo", async () => {
  const worker = resolve(import.meta.dir, ".."), [fingerprint, planning] = await Promise.all([
    startupModules(join(worker, "👷️worker.ts")),
    startupModules(resolve(worker, fixture.planningOnlyFiles[0]!)),
  ]);
  for (const name of fixture.planningOnlyFiles) {
    expect(planning.has(resolve(worker, name)), name).toBe(true);
    expect(fingerprint.has(resolve(worker, name)), name).toBe(false);
  }
  expect(fingerprint.size).toBeLessThan(planning.size);
});

test("the Cargo fingerprint worker sends the exact independently computed digest", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cargo-fingerprint-"));
  const database = new Database(":memory:");
  try {
    await mkdir(join(root, "src"));
    await writeFile(join(root, "Cargo.toml"), fixture.manifest);
    await writeFile(join(root, "src", "lib.rs"), fixture.source);
    const args = Object.freeze([...fixture.args]);
    const expected = await cargoFingerprintV1(root, root, args, {});
    const actual = await cargoFingerprintInWorkerV1(root, root, args, {});
    const hash = (text: string): string => Buffer.from(sha256(new TextEncoder().encode(text))).toString("hex");
    const manifest = hash(fixture.manifest);
    const files: Readonly<Record<string, string>> = {"Cargo.toml":manifest,"src/lib.rs":hash(fixture.source)};
    const crate = hash(fixture.crateReadOrder.map(path=>path+"\0"+files[path]+"\n").join(""));
    const independent = hash(JSON.stringify({
      selection: {workspace:false,packages:[fixture.package],excluded:[]},
      command:args.slice(args.indexOf("--")+1),environment:[],rootFiles:[["Cargo.toml",manifest]],
      workspaces:[["Cargo.toml",manifest,"absent"]],crates:[[fixture.package,crate]],
    }));
    const check = database.query<{ valid: number }, [string, number]>("SELECT length(?1) = ?2 AND ?1 NOT GLOB '*[^0-9a-f]*' valid");
    expect(check.get(actual, fixture.digestHexCharacters)?.valid).toBe(1);
    expect(independent).toBe(fixture.digest);
    expect(actual).toBe(independent);
    expect(actual).toBe(expected);
  } finally {
    database.close();
    await rm(root, { force: true, recursive: true });
  }
});

test("planning still loads the scheduler when asked for a plan and fingerprint cancellation joins the worker", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cargo-plan-"));
  try {
    await mkdir(join(root,"src"));
    await writeFile(join(root,"Cargo.toml"),fixture.manifest);
    await writeFile(join(root,"src","lib.rs"),fixture.source);
    const environment={SEMIO_HOST_CAPACITY_DIRECTORY:join(root,"unused-host-estimates")};
    const expected=await planScheduledCargoV1(root,root,fixture.args,environment);
    expect(expected.fingerprint).toBe(fixture.digest);
    expect(await cargoPlanInWorkerV1(root,root,fixture.args,environment)).toEqual(expected);

    const abort=new AbortController(), reason=Error("fingerprint cancelled");
    const pending=cargoFingerprintInWorkerV1(root,root,fixture.args,environment,abort.signal);
    abort.abort(reason);
    await expect(pending).rejects.toBe(reason);
    await expect(cargoFingerprintInWorkerV1(root,root,fixture.args,environment,abort.signal)).rejects.toBe(reason);
  }finally{await rm(root,{force:true,recursive:true});}
});
