import assert from "node:assert/strict";
import { lstat, readFile } from "node:fs/promises";
import { join, relative } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";
import { bimCombinedScheduleReviewPinV1 } from "./bim-final-source.ts";

const runId = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;
const digest = /^[0-9a-f]{64}$/u;
const reportPin = "63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
const predecessorPin = "25ed5c3d738f83819ed7f23a77f3f3a16148206e84644dcc6f3acba32810a49b";
type Run = Readonly<{ id: string; version: number; pid: number; command: string; state: string; exitCode?: number }>;
type Ports<T> = Readonly<{
  readRun(): Promise<Run | undefined>;
  alive(pid: number): Promise<boolean>;
  wait(): Promise<void>;
  lease(body: () => Promise<T>): Promise<T>;
  previewPin(): Promise<string>;
  launch(previewPin: string): Promise<T>;
}>;

/** ⏳ Starts the combined release after the exact approved predecessor exits successfully. */
export async function followCombinedReleaseV1<T>({ id, command, signal }: { id: string; command: string; signal: AbortSignal }, ports: Ports<T>) {
  assert.match(id, runId);
  const pid = Number(id.split("-")[1]);
  const expected = command.replaceAll("\\", "/");
  const recorded = async () => {
    signal.throwIfAborted();
    const run = await ports.readRun();
    if (!run) return undefined;
    assert.ok(run.version === 1 && run.id === id && run.pid === pid, "Unexpected predecessor run identity");
    const observed = typeof run.command === "string" ? run.command.replaceAll("\\", "/") : "";
    assert.ok(observed.includes("/bim-ifc-direct-continuation.ts --run " + reportPin.slice(0, 20)) &&
      expected.startsWith(observed), "Unexpected predecessor run command");
    return run;
  };

  let run = await recorded();
  while (!run || run.state === "running") {
    if (!await ports.alive(pid)) {
      run = await recorded();
      assert.ok(run && run.state !== "running", "Predecessor run has no live process or terminal receipt");
      break;
    }
    await ports.wait();
    run = await recorded();
  }
  assert.ok(run?.state === "finished" && run.exitCode === 0, "Predecessor did not finish successfully");
  signal.throwIfAborted();
  return ports.lease(async () => {
    const current = await recorded();
    assert.ok(current?.state === "finished" && current.exitCode === 0, "Predecessor terminal record changed");
    const pin = await ports.previewPin();
    assert.match(pin, digest, "Expected exact approved preview pin");
    signal.throwIfAborted();
    return ports.launch(pin);
  });
}

function processAlive(pid: number): boolean {
  assert.ok(Number.isSafeInteger(pid) && pid > 0, "Invalid release owner PID");
  try { process.kill(pid, 0); return true; }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === "EPERM") return true;
    if ((error as NodeJS.ErrnoException).code === "ESRCH") return false;
    throw error;
  }
}

async function main(args: string[]) {
  const [id, reviewPin, ...extra] = args;
  assert.ok(id && runId.test(id) && reviewPin === bimCombinedScheduleReviewPinV1 && extra.length === 0, "Provide the exact managed predecessor run ID and current combined review pin");
  const folder = import.meta.dirname, root = join(folder, "🗑️generated"), workspace = process.cwd();
  const controller = new AbortController(), { signal } = controller;
  const stop = () => controller.abort(new Error("Combined release follower interrupted"));
  process.once("SIGINT", stop);
  process.once("SIGTERM", stop);
  const wait = () => delay(45_000, undefined, { signal });
  const read = async (path: string) => {
    signal.throwIfAborted();
    const info = await lstat(path);
    assert.ok(info.isFile() && info.size <= 1024 * 1024, "Expected bounded physical release evidence");
    return readFile(path, { signal });
  };
  const predecessor = join(folder, "bim-ifc-direct-continuation.ts");
  const launch = join(folder, "bim-combined-release-handoff.ts");
  const policy = [launch, ...["bim-combined-source-handoff.ts", "bim-final-source.ts", "bim-ifc-lturn-route-plan.ts", "bim-ifc-extended-scope-evidence.ts", "bim-browser-suite.mjs"].map(name => join(folder, name))];
  const policyPins = () => Promise.all(policy.map(async path => Bun.SHA256.hash(await read(path), "hex")));
  const command = "repo tools exec --light bun -- ./" + relative(workspace, predecessor).replaceAll("\\", "/") +
    " --run " + reportPin + " " + predecessorPin;
  const runFile = join(workspace, ".cache", "f", "runs", id, "run.json");
  const canonical = join(root, "bim-ifc-successor-watch-owner");
  try {
    await withBimContinuationLeaseV1(join(root, "bim-combined-follow-owner"), async () => {
      const pinned = await policyPins();
      console.log(JSON.stringify({ status: "following-combined-predecessor", run: id, launcherPin: pinned[0], reviewPin }));
      const result = await followCombinedReleaseV1({ id, command, signal }, {
        async readRun() {
          try { return JSON.parse((await read(runFile)).toString("utf8")); }
          catch (error) {
            if (error instanceof SyntaxError || (error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
            throw error;
          }
        },
        async alive(pid) { return processAlive(pid); },
        wait,
        async lease(body) {
          for (;;) {
            signal.throwIfAborted();
            let entered = false;
            try {
              return await withBimContinuationLeaseV1(canonical, async () => {
                entered = true;
                return body();
              });
            } catch (error) {
              if (entered || (error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
              try {
                const owner = JSON.parse((await read(join(canonical, "owner.json"))).toString("utf8"));
                assert.ok(processAlive(owner.pid), "Canonical watch lease has no live owner");
              } catch (ownerError) {
                if ((ownerError as NodeJS.ErrnoException).code !== "ENOENT") throw ownerError;
                const info = await lstat(canonical).catch(error => {
                  if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
                  throw error;
                });
                if (!info) continue;
                assert.ok(info.isDirectory() && Date.now() - info.mtimeMs <= 30_000, "Canonical watch lease has no owner record");
              }
              await wait();
            }
          }
        },
        async previewPin() { return Bun.SHA256.hash(await read(join(root, "bim-candidate-source-ifc-preview.json")), "hex"); },
        async launch(previewPin) {
          assert.deepEqual(await policyPins(), pinned, "Combined release policy changed during follow");
          console.log(JSON.stringify({ status: "starting-combined-build", previewPin }));
          const { runBimCombinedBuildWithWatchLeaseV1 } = await import("./bim-combined-release-handoff.ts");
          return runBimCombinedBuildWithWatchLeaseV1({ folder, workspace, previewPin, signal });
        },
      });
      console.log(JSON.stringify({ status: "combined-evidence-ready", ...result }));
    });
  } catch (error) {
    if (!signal.aborted) throw error;
    console.log(JSON.stringify({ status: "combined-follower-interrupted", run: id, reviewPin }));
    process.exitCode = 130;
  } finally {
    process.off("SIGINT", stop);
    process.off("SIGTERM", stop);
  }
}

if (import.meta.main) await main(process.argv.slice(2));
