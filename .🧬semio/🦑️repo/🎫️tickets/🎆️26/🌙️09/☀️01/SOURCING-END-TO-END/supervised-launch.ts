import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join, relative, resolve } from "node:path";
import { sourcingAcceptanceCutV1, sourcingIngressManifestMatchesV1, withSourcingAcceptanceSourceV1 } from "./sourcing-acceptance-source.ts";

type Stage = "readiness" | "startup" | "journeys";
let failureStage:Stage = "readiness", failureDirectory:string | undefined;
export function failureEvidence(stage:Stage) { return {stage}; }

type Lease = {owner:string;pid:number;startedAtMs:number;origin:string;state:string;variant:string};
type Ancestor = {pid:number;started:string};
export function selectLease(rows:readonly Lease[], old:Lease, supervisor:number, ancestry:readonly Ancestor[] | ((pid:number)=>readonly Ancestor[])): Lease | undefined {
  const chain = (pid:number) => typeof ancestry === "function" ? ancestry(pid) : ancestry;
  const matches = rows.filter(row => row.variant === "sourcing" && row.state === "serving" && row.pid !== old.pid && chain(row.pid).some(item => item.pid === supervisor));
  assert.ok(matches.length <= 1, "Ambiguous supervised serving leases");
  const lease = matches[0];
  if (lease) assert.ok(lease.startedAtMs > old.startedAtMs, "Serving lease did not start after prior lease");
  return lease;
}
export function ensureStable(expected:Lease, observed:Lease | undefined, ancestry:readonly Ancestor[], supervisor:number) {
  assert.deepEqual(observed, expected, "Serving lease drifted");
  assert.ok(ancestry.some(row => row.pid === supervisor), "Supervisor ancestry lost");
}
export function assertLauncherAlive(exited:boolean, expectedSupervisor:string, supervisor:string | undefined, expectedRoot:string, root:string | undefined) {
  assert.ok(!exited, "Launcher exit file appeared, including a reused-owner exit");
  assert.equal(supervisor, expectedSupervisor, "Supervisor exited or PID changed");
  assert.equal(root, expectedRoot, "Launcher exited or PID changed");
}
export function parseBrowserReceipt(output:string) {
  const row = JSON.parse(output.trim().split(/\r?\n/).at(-1)!);
  assert.ok(row && typeof row.url === "string" && Array.isArray(row.activated) && Array.isArray(row.outcomes));
  return { url:row.url, activated:row.activated.map((item:any) => ({pluginId:item.pluginId, artifactSha256:item.artifactSha256})), outcomes:row.outcomes.map((item:any) => ({locale:item.locale, ready:item.ready, panels:item.panels})) };
}
export function journeyCommand(path:string) {
  return ["tools", "exec", "--light", "python", "--", "-c", 'import subprocess,sys; sys.exit(subprocess.call(["sh",sys.argv[1]]))', path];
}
async function main() {
  const [attemptArg, exitArg, supervisorArg, rootArg, priorOwner, priorPidArg, priorStartArg, priorBrowserArg, cutArg, ...extra] = process.argv.slice(2);
  assert.ok(extra.length === 0 && (cutArg === undefined || cutArg.startsWith("--source-cut=")));
  const cut = sourcingAcceptanceCutV1(cutArg?.slice("--source-cut=".length));
  assert.ok(attemptArg && exitArg && priorOwner && priorBrowserArg);
  const supervisor = Number(supervisorArg), rootPid = Number(rootArg), priorPid = Number(priorPidArg), priorStart = Number(priorStartArg);
  for (const n of [supervisor, rootPid, priorPid, priorStart]) assert.ok(Number.isSafeInteger(n) && n > 0);
  const root = process.cwd(), generated = resolve(import.meta.dir, "🗑️generated"), attempt = resolve(attemptArg), exit = resolve(exitArg);
  assert.equal(dirname(attempt), generated, "Attempt must be a new direct generated directory");
  const exitRelative = relative(generated, exit);
  assert.ok(exitRelative && exitRelative !== ".." && !exitRelative.startsWith("../") && !exitRelative.startsWith("..\\") && !isAbsolute(exitRelative), "Exit file must be inside generated");
  await mkdir(attempt);
  failureDirectory = attempt;
  const activation = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation");
  const { listServeInstancesV1, readServeInstanceLeaseV1, serveInstanceLayoutV1 } = await import(join(activation, "🪪️instance/🟦️.ts"));
  const { readActivationReceipt } = await import(join(activation, "🟦️.ts"));
  const { systemAncestryV1 } = await import(join(root, "🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"));
  const chain = (pid:number) => systemAncestryV1(process.platform, pid, 32);
  const supervisorRow = chain(supervisor).find((row:Ancestor) => row.pid === supervisor);
  const rootRow = chain(rootPid).find((row:Ancestor) => row.pid === rootPid);
  assert.ok(supervisorRow && rootRow && chain(rootPid).some((row:Ancestor) => row.pid === supervisor), "Launcher ancestry unavailable");
  const guard = () => {
    const s = chain(supervisor).find((row:Ancestor) => row.pid === supervisor);
    const r = chain(rootPid).find((row:Ancestor) => row.pid === rootPid);
    assertLauncherAlive(existsSync(exit), supervisorRow.started, s?.started, rootRow.started, r?.started);
  };
  const old = {owner:priorOwner,pid:priorPid,startedAtMs:priorStart,origin:"",state:"serving",variant:"sourcing"};
  const priorBrowser = JSON.parse(await readFile(resolve(priorBrowserArg), "utf8"));
  const oldMain = priorBrowser.activated.filter((row:any) => row.pluginId === "sourcing");
  assert.equal(oldMain.length, 1); assert.match(oldMain[0].artifactSha256, /^[a-f0-9]{64}$/);
  const listLeases = () => listServeInstancesV1(root, "prototype", undefined, cut);
  return withSourcingAcceptanceSourceV1(root, cut, async ({ ingressFile, ingressSha256:sourceHash }) => {
    const deadline = Date.now() + 2 * 60 * 60 * 1000;
    let lease:Lease | undefined;
    while (Date.now() < deadline) {
      guard();
      assert.equal(createHash("sha256").update(await readFile(ingressFile)).digest("hex"), sourceHash, "Ingress source drifted");
      const candidate = selectLease(listLeases(), old, supervisor, chain);
      if (candidate) {
        assert.ok(chain(candidate.pid).some((row:Ancestor) => row.pid === rootPid), "Lease is not a descendant of the selected launcher");
        const layout = serveInstanceLayoutV1(root, candidate.owner, "sourcing", "prototype", cut);
        const receipt = readActivationReceipt(layout.activation);
        const main = receipt.plugins.filter((row:any) => row.pluginId === "sourcing");
        assert.equal(main.length, 1);
        const proof = JSON.parse(await readFile(join(layout.modules, "🪵️sourcing", "🧾️sources.json"), "utf8"));
        const matches = main[0].artifactSha256 !== oldMain[0].artifactSha256 && sourcingIngressManifestMatchesV1(proof, sourceHash);
        if (cut) assert.ok(matches, "Serving retained artifact differs from its selected source");
        if (!matches) { await new Promise(resolve => setTimeout(resolve, 2000)); continue; }
        assert.equal(createHash("sha256").update(await readFile(ingressFile)).digest("hex"), sourceHash, "Ingress source drifted");
        const url = new URL(candidate.origin);
        assert.match(url.origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]{3,4}$/);
        let status = 0;
        try { status = (await fetch(url.origin + "/", {signal:AbortSignal.timeout(5000),redirect:"error"})).status; } catch {}
        if (status === 200) {
          guard(); ensureStable(candidate, readServeInstanceLeaseV1(layout), chain(candidate.pid), supervisor);
          assert.deepEqual(readActivationReceipt(layout.activation), receipt);
          lease = candidate; break;
        }
      }
      await new Promise(resolve => setTimeout(resolve, 2000));
    }
    assert.ok(lease, "Timed out waiting for supervised serving lease and HTTP readiness");
    const selected = lease, layout = serveInstanceLayoutV1(root, selected.owner, "sourcing", "prototype", cut);
    const selectedReceipt = readActivationReceipt(layout.activation);
    const stable = () => { guard(); ensureStable(selected, selectLease(listLeases(), old, supervisor, chain), chain(selected.pid), supervisor); ensureStable(selected, readServeInstanceLeaseV1(layout), chain(selected.pid), supervisor); assert.ok(chain(selected.pid).some((row:Ancestor) => row.pid === rootPid), "Launcher ancestry lost"); assert.deepEqual(readActivationReceipt(layout.activation), selectedReceipt, "Activation receipt drifted"); assert.equal(createHash("sha256").update(readFileSync(ingressFile)).digest("hex"), sourceHash, "Ingress source drifted"); };
    await writeFile(join(attempt,"sourcing-dev-http-ready.json"),JSON.stringify({url:selected.origin+"/",status:200})+"\n",{flag:"wx"});
    const env = {...process.env, SOURCING_ACCEPTANCE_CUT:cut?.sourceDigest, SOURCING_BROWSER_ATTEMPT_DIR:attempt, SOURCING_BROWSER_RECEIPT:join(attempt,"browser.json"), SOURCING_PRIOR_BROWSER:resolve(priorBrowserArg), SOURCING_PRIOR_OWNER:priorOwner, SOURCING_PRIOR_PID:String(priorPid), SOURCING_PRIOR_STARTED_AT_MS:String(priorStart), SOURCING_URL:selected.origin+"/", SOURCING_ACTIVATION_ACTION:"launch", JOURNEY_OUTPUT:join(attempt,"journeys")};
    const run = async (args:string[], output:string, timeout:number, browser:boolean) => {
      stable();
      const child = spawn("repo",args,{cwd:root,env,stdio:["ignore","pipe","pipe"]});
      let out = "", err = "", failure:unknown, grace:ReturnType<typeof setTimeout> | undefined;
      const stop = (reason:unknown) => {
        if (failure) return;
        failure = reason; child.kill("SIGINT");
        grace = setTimeout(() => {child.kill("SIGKILL"); child.stdout.destroy(); child.stderr.destroy();}, 10000);
      };
      child.stdout.on("data", chunk => {out += chunk; if(out.length > 1_000_000) stop(Error("Acceptance output limit exceeded"));});
      child.stderr.on("data", chunk => {err += chunk; if(err.length > 1_000_000) stop(Error("Acceptance output limit exceeded"));});
      const timer = setInterval(() => { try { stable(); } catch(e) { stop(e); } }, 5000);
      const timeoutId = setTimeout(() => stop(Error("Acceptance phase timed out")), timeout);
      const code = await new Promise<number | null>((done,reject) => {child.once("error",reject); child.once("close",done);}).finally(() => {clearInterval(timer); clearTimeout(timeoutId); if (grace) clearTimeout(grace);});
      if (failure) throw failure;
      assert.equal(code,0,browser ? "Bilingual startup failed" : "Journey runner failed"); stable();
      await writeFile(output,browser ? JSON.stringify(parseBrowserReceipt(out)) + "\n" : "Acceptance runner completed\n",{flag:"wx"});
    };
    failureStage = "startup";
    await run(["tools","exec","bun","--",join(import.meta.dir,"check-sourcing-browser-retry.ts")],join(attempt,"browser.json"),15*60*1000,true);
    failureStage = "journeys";
    await run(journeyCommand(join(import.meta.dir,"run-all-journeys.sh")),join(attempt,"runner.stdout"),2*60*60*1000,false);
    stable();
    await writeFile(join(attempt,"complete.json"),JSON.stringify({url:selected.origin+"/",owner:selected.owner,pid:selected.pid,startedAtMs:selected.startedAtMs,sourceContentSha256:sourceHash,...(cut ? {sourceCutDigest:cut.sourceDigest} : {})})+"\n",{flag:"wx"});
  });
}
if (import.meta.main) main().catch(async error => { if (failureDirectory) await writeFile(join(failureDirectory,"failure.json"), JSON.stringify(failureEvidence(failureStage)) + "\n", {flag:"wx"}).catch(() => {}); console.error("Supervised acceptance failed:", error instanceof Error ? error.message : "unknown error"); process.exitCode = 1; });
