/** 🧭️ Build, build-dev, publish and dev commands and the local bootstrap launch gate.
 * @see ../../📦️packages/🦀️rust/📜️script.ts
 */
import { scriptCompilerAdmissionControlV1 as exactCargoCallerControlV1 } from "@semio-tech/process/compiler-capacity";
import { withRepositoryDevelopmentStateV1 } from "@semio-tech/repo-lib/storage";
import { verifyCapturedCargoArtifactsV1 } from "@semio-tech/process/native-build";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { buildBudgetMs } from "@semio-tech/process/budget";
import { terminateOwnedChildTree } from "@semio-tech/process/execution";
import { parseLocalSessionBrokerRecordV1, parseLocalSessionRequestV1, parseLocalSessionV1 } from "@semio-tech/framework-os/modules/directory/local-session/broker/schema";
import { randomBytes } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { spawn, type ChildProcess } from "node:child_process";
import { buildAdmittedCargoArtifactsV1 } from "@semio-tech/process/cargo-test";
import { workspaceCargoVersion } from "@semio-tech/repo-lib/cargo";
import { packageNativeRelease, signExecutableForDistribution } from "@semio-tech/process/native-build";
import { OS_HUB_PORT, OS_HUB_PORT_ENV } from "@semio-tech/repo-lib/dev";
import { runCmd, orchestratorBudgetOpts } from "@semio-tech/process/execution";
import { BundleScript, withHandledScriptInvocationSignalV1 } from "@semio-tech/process/routing";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import { hubSchemaExport } from "../../📦️packages/🟦️typescript/🟦️.ts";
import { deliverCredentialEnvelopeToChild, sealedDirectChildEnvironment } from "../../🔐️auth/📤️credential-delivery/🟦️.ts";
import { proveMcpCredentialSourceOrder, proveNativeCredentialSourceOrder } from "../../🔐️auth/🧪️tests/🧭️credential-source-order/🟦️.ts";
import { issueLocalCredential, parseLocalAdminCapabilityV1, withLocalSessionBrokerV1 } from "../../🚀️local-bootstrap/🔐️credential-issuance/🟦️.ts";
import { type LocalProfile } from "../../🚀️local-bootstrap/🛂authentication/🟦️.ts";
import { ensureHubBackend, finishLocalHub, HUB_BINARY_SOURCES_FILE, HUB_DEV_BINARY_TARGET, hubBackendIdentity, hubBackendName, type HubBackendName, hubDevBinaryPath, LOCAL_HUB_ADMINISTRATOR_PROFILE, LOCAL_HUB_ADMINISTRATOR_SUBJECT, LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES, LOCAL_HUB_DEVELOPMENT_PROFILES, waitForLocalHubExitV1, withPublishedDevelopmentLocalHubHostV1, startLocalHub, waitForReadiness } from "../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { trustedBootstrapBuildControl, UNLIMITED_TRUSTED_BUILD_DEADLINE_MS } from "../../🏗️bootstrap/🧾️provenance/🗃️bootstrap-bundle/🟦️.ts";
import { validateAndPublishTrustedCandidate } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🟦️.ts";
import { withMaterializedTrustedCatalogBundleV1 } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import { trustedBootstrapCurrent } from "../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🔄️rotation-and-current-pointer/🟦️.ts";
import { trustedBootstrapSelectPackages } from "../../🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { buildAdminSpa, openExternalBrowser, startMcpWorkspaceChild, waitForUiReadiness } from "../../🚀️local-bootstrap/🧰️mcp-process-support/🟦️.ts";
import { type LocalAdminRelay, type LocalBrowserRelay, startLocalAdminRelay, startLocalBrowserRelay } from "../../🚀️local-relay/🛰️servers/🟦️.ts";
import { startToolV1 } from "../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { runtimeCommandNameV1 } from "../../../🧰️framework/🔨️modules/⚙️runtime/🏷️identity/🟦️.ts";

/** 🪢️ Retains the exact Native child through exit or the owning Script's cancellation. */
export function awaitNativeHubChildV1(child:ChildProcess,control:ResourceLeaseControl):Promise<void>{
 return new Promise<void>((resolveExit,rejectExit)=>{
  const cancel=()=>{terminateOwnedChildTree(child);};
  if(child.exitCode!==null||child.signalCode!==null){rejectExit(Error("secure native WGPU child exited before ownership settled"));return;}
  let failure:Error|undefined;
  control.signal.addEventListener("abort",cancel,{once:true});if(control.signal.aborted)cancel();
  child.once("error",error=>{failure=error;cancel();});
  child.once("close",(code,signal)=>{control.signal.removeEventListener("abort",cancel);if(failure)rejectExit(failure);else if(control.signal.aborted)rejectExit(control.signal.reason);else if(code===0&&signal===null)resolveExit();else rejectExit(Error(`secure native WGPU child exited with status ${code} signal ${signal}`));});
 });
}

/** 🪢️ Retains the exact MCP child through its stream-closing terminal event. */
export function awaitMcpHubChildV1(child:ChildProcess):Promise<Readonly<{code:number|null;signal:NodeJS.Signals|null;error?:Error}>>{return new Promise(resolve=>{let failure:Error|undefined;child.once("error",error=>{failure=error});child.once("close",(code,signal)=>resolve(Object.freeze({code,signal,...(failure?{error:failure}:{})})));});}

/** 🧹️ Retires the exact MCP child before closing its issuing Hub. */
export async function retireMcpBeforeHubV1(terminal:Promise<unknown>|undefined,finish:()=>Promise<void>):Promise<void>{await terminal;await finish();}

/** ⏳️ Proves the two launch-route boundaries a fresh `OS_HUB_DATA` boot depends on: an unset
 * `SEMIO_BUILD_BUDGET_MS` (the repository's unlimited budget, `0`) never presents as an already expired
 * deadline, and a missing staged executable is staged through its own build target before it is reported. */
export class LocalBootstrapLaunchCheckScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments.length) throw new Error("local-bootstrap-launch-check accepts no arguments");
    const assert: (typeof import("node:assert"))["strict"] = (await import("node:assert/strict")).default;
    const { tmpdir } = await import("node:os");
    const configured = process.env.SEMIO_BUILD_BUDGET_MS;
    delete process.env.SEMIO_BUILD_BUDGET_MS;
    try {
      assert.equal(buildBudgetMs(), 0);
      const unlimited = trustedBootstrapBuildControl(buildBudgetMs());
      try {
        assert.equal(unlimited.control.cancelled(), false);
        const remaining = unlimited.control.remainingMs();
        assert(remaining > 0 && Number.isSafeInteger(remaining) && remaining <= UNLIMITED_TRUSTED_BUILD_DEADLINE_MS);
        assert(remaining > UNLIMITED_TRUSTED_BUILD_DEADLINE_MS - 60_000);
      } finally {
        unlimited.close();
      }
      const opted = trustedBootstrapBuildControl(5_000);
      try {
        assert(opted.control.remainingMs() > 0 && opted.control.remainingMs() <= 5_000);
      } finally {
        opted.close();
      }
      const expired = trustedBootstrapBuildControl(-1);
      try {
        assert(expired.control.remainingMs() > 0);
      } finally {
        expired.close();
      }
    } finally {
      if (configured === undefined) delete process.env.SEMIO_BUILD_BUDGET_MS;
      else process.env.SEMIO_BUILD_BUDGET_MS = configured;
    }
    const stagingRoot = mkdtempSync(join(tmpdir(), "hub-dev-binary-"));
    try {
      const staged = join(stagingRoot, "dist", "build-dev", process.platform === "win32" ? "os-hub.exe" : "os-hub");
      let attempts = 0;
      assert.throws(
        () => hubDevBinaryPath(stagingRoot, { stage: () => (attempts += 1) && 1 }),
        (error: Error) => error.message.includes(HUB_DEV_BINARY_TARGET) && error.message.includes(staged) && error.message.includes("status 1"),
      );
      assert.equal(attempts, 1);
      assert.throws(
        () => hubDevBinaryPath(stagingRoot, { stage: () => (attempts += 1) && 0 }),
        (error: Error) => error.message.includes(HUB_DEV_BINARY_TARGET),
      );
      assert.equal(attempts, 2);
      assert.equal(
        hubDevBinaryPath(stagingRoot, {
          stage: () => {
            attempts += 1;
            mkdirSync(dirname(staged), { recursive: true });
            writeFileSync(staged, "staged");
            return 0;
          },
        }),
        staged,
      );
      assert.equal(attempts, 3);
      assert.equal(hubDevBinaryPath(stagingRoot, { stage: () => (attempts += 1) && 0 }), staged);
      assert.equal(attempts, 4);
      assert.throws(
        () => hubDevBinaryPath(stagingRoot, { stage: () => (attempts += 1) && 1 }),
        (error: Error) => error.message.includes(HUB_DEV_BINARY_TARGET) && error.message.includes("status 1"),
      );
      assert.equal(attempts, 5);
    } finally {
      rmSync(stagingRoot, { recursive: true, force: true });
    }
    const brokerCases = JSON.parse(readFileSync(join(this.repoRoot, "🌎️hub/🚀️local-bootstrap/🧪️tests/🧫️fixtures/🎫️session-broker-v1/🔣️.json"), "utf8")) as { readonly cases: readonly { readonly id: string; readonly def: "LocalSessionBrokerRecordV1" | "LocalSessionRequestV1" | "LocalSessionV1" | "LocalAdminCapabilityV1"; readonly value: unknown; readonly valid: boolean }[] };
    const brokerParsers = { LocalSessionBrokerRecordV1: parseLocalSessionBrokerRecordV1, LocalSessionRequestV1: parseLocalSessionRequestV1, LocalSessionV1: parseLocalSessionV1, LocalAdminCapabilityV1: parseLocalAdminCapabilityV1 } as const;
    for (const row of brokerCases.cases) {
      const ajv = hubSchemaExport(this.repoRoot, `schema://hub.local-bootstrap/${row.def}`)(row.value) === true;
      let parsed = true;
      try {
        brokerParsers[row.def](row.value);
      } catch {
        parsed = false;
      }
      assert.equal(ajv, row.valid, `session broker case ${row.id}: Ajv disagrees with the fixture`);
      assert.equal(parsed, row.valid, `session broker case ${row.id}: TypeScript parser disagrees with the fixture`);
    }
    assert(brokerCases.cases.some((row) => row.valid) && brokerCases.cases.some((row) => !row.valid));
    console.log(`local-bootstrap-launch: unlimited-budget=1 opted-budget=1 negative-budget=1 staging-cases=5 session-broker-cases=${brokerCases.cases.length} (ajv+parser agree) passed`);
  }
}

/** 📦️ Stages the release-profile `os-hub` binary as the project's `dist/build` deliverable. The hub owns
 * this the same way it owns `build-dev`, so `📋️project.json` names only this package's `📜️script.ts`. */
export class BuildScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Select build through the build tool without additional arguments");
    await buildAdmittedCargoArtifactsV1(join(this.root, "Cargo.toml"), ["--release", "--bin", "os-hub"], this.repoRoot, {producer:"artifact",invocation:this.invocation,consume:verifyCapturedCargoArtifactsV1,control: scriptCompilerAdmissionControlV1(this.invocation, "cargo:build", 0),  output: "dist/build", sourcesRecord: HUB_BINARY_SOURCES_FILE });
    signExecutableForDistribution(join(this.root, "dist", "build", process.platform === "win32" ? "os-hub.exe" : "os-hub"));
  }
}

/** 🚚️ Packages `build`'s staged release binary as a versioned, checksummed tarball under
 * `dist/publish` — the missing link between "a release binary compiles" and "an operator can be
 * handed one". Local artifact only: nothing is uploaded or pushed anywhere, and where the tarball
 * goes next is a deployment decision this repository does not take. Reached through the root
 * `repo ./📜️script.ts publish os-hub`. */
export class PublishScript extends BundleScript {
  run(args: string[]): void {
    if (args.length) throw new Error("Select publish through the build tool without additional arguments");
    packageNativeRelease({
      binary: join(this.root, "dist", "build", process.platform === "win32" ? "os-hub.exe" : "os-hub"),
      name: "os-hub",
      version: workspaceCargoVersion(this.repoRoot),
      output: join(this.root, "dist", "publish"),
    });
  }
}

/** 🏗️ Stages the dev-profile `os-hub` binary as a cached package deliverable, mirroring
 * `framework-renderer-wgpu:native-build`'s `dist/native-<profile>` pattern, so `DevScript` execs a
 * built artifact instead of running `cargo build` inline on every launch. */
export class BuildDevScript extends BundleScript {
  async run(args: string[]): Promise<void> {
    if (args.length) throw new Error("Select build-dev through the build tool without additional arguments");
    await buildAdmittedCargoArtifactsV1(join(this.root, "Cargo.toml"), ["--bin", "os-hub"], this.repoRoot, {producer:"artifact",invocation:this.invocation,consume:verifyCapturedCargoArtifactsV1,control: scriptCompilerAdmissionControlV1(this.invocation, "cargo:build", 0),  output: "dist/build-dev", sourcesRecord: HUB_BINARY_SOURCES_FILE });
  }
}

/** 🐘️ Points BOTH durable halves of a `dev postgres` / `dev neo4j` launch at that backend.
 *
 * Zero-touch: without a caller-named server (`OS_HUB_DATABASE_URL` for postgres, `OS_HUB_NEO4J_URI` for neo4j) the
 * launch reuses — or starts — the persistent development server `os-hub-ts:backend-up` manages
 * (`ensureHubBackend`, `🌎️hub/compose.yaml`), and takes every hub variable it declares. A caller-named server keeps
 * the caller's variables; only the directory half is filled from the storage half when unset.
 *
 * 🧵️ Both halves reach `sqlx`/`neo4rs` through `db_storage::DbIoAsyncDriverRuntime`, the bounded runtime the
 * storage layer owns: a driver future is never polled on a `WorkerPool` worker, which has no Tokio context and
 * aborted the process before that seam existed (ticket 26/09/18 D4). */
async function applyExternalBackendEnvironment(repoRoot: string, name: HubBackendName): Promise<void> {
  const named = name === "postgres" ? process.env.OS_HUB_DATABASE_URL : process.env.OS_HUB_NEO4J_URI;
  if (!named) {
    const server = await ensureHubBackend(repoRoot, hubBackendIdentity(name), { onProgress: (progress) => console.log(`[INFO] ${progress.name} backend ${progress.phase} ${progress.elapsedSeconds} s`) });
    for (const [key, value] of Object.entries(server.env)) process.env[key] ??= value;
    console.log(`[INFO] dev ${name}: backend server ${server.host}:${server.port} (container ${server.identity.container}; remove with os-hub-ts:backend-down)`);
    return;
  }
  process.env.OS_HUB_STORAGE_BACKEND = name;
  process.env.OS_HUB_DIRECTORY_BACKEND ??= name;
  if (process.env.OS_HUB_DIRECTORY_BACKEND === "postgres") process.env.OS_HUB_DIRECTORY_DATABASE_URL ??= process.env.OS_HUB_DATABASE_URL;
  if (process.env.OS_HUB_DIRECTORY_BACKEND === "neo4j") {
    process.env.OS_HUB_DIRECTORY_NEO4J_URI ??= process.env.OS_HUB_NEO4J_URI;
    process.env.OS_HUB_DIRECTORY_NEO4J_USER ??= process.env.OS_HUB_NEO4J_USER;
    process.env.OS_HUB_DIRECTORY_NEO4J_PASSWORD ??= process.env.OS_HUB_NEO4J_PASSWORD;
  }
  if (!process.env.OS_HUB_DIRECTORY_DATABASE_URL && process.env.OS_HUB_DIRECTORY_BACKEND === "postgres") throw new Error("OS_HUB_DIRECTORY_BACKEND=postgres needs OS_HUB_DIRECTORY_DATABASE_URL");
  if (!process.env.OS_HUB_DIRECTORY_NEO4J_URI && process.env.OS_HUB_DIRECTORY_BACKEND === "neo4j") throw new Error("OS_HUB_DIRECTORY_BACKEND=neo4j needs OS_HUB_DIRECTORY_NEO4J_URI (for example bolt://127.0.0.1:7687)");
}

/** 🔗️ `runCargo`'s `env` arg replaces `process.env` wholesale (see `runCmdInternal`'s
 * `opts.env ?? process.env`), so this inherits the full process env and only defaults the port —
 * otherwise the launcher's `OS_HUB_PORT`/`OS_HUB_DATA` (and `PATH`) would be silently dropped. */
export class DevScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    buildAdminSpa(this.repoRoot);
    const external = segments[0] === "postgres" || segments[0] === "neo4j" ? hubBackendName(segments[0]) : undefined;
    const phaseControl=exactCargoCallerControlV1(this.invocation,"hub:development",0);
    if (external) await applyExternalBackendEnvironment(this.repoRoot, external);
    const secureSuite = segments[0] === "secure-suite";
    const secureNative = secureSuite || segments[0] === "secure-native";
    const secureMcp = secureSuite || segments[0] === "secure-mcp";
    const secureAdmin = secureSuite || segments[0] === "secure-admin";
    const nativeDocument = secureNative && (segments.length === 4 || segments.length === 6 && segments[4] === "--surface") && segments[1] === "--document" ? {spaceId:segments[2]!,documentId:segments[3]!,...(segments.length===6?{surfaceId:segments[5]!}:{})} : undefined;
    if(secureNative&&segments.length!==1&&!nativeDocument)throw Error("Expected secure-native or secure-suite with optional --document <space> <document> [--surface <id>]");
    if (secureNative) {
      proveNativeCredentialSourceOrder(this.repoRoot);
      runCmd("bun", ["repo", "run", "@semio-tech/framework-renderer-wgpu:native-build", "--", process.env.SEMIO_PLUGIN ?? "s"], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
    }
    if (secureMcp) {
      proveMcpCredentialSourceOrder(this.repoRoot);
      runCmd("bun", ["repo", "run", "@semio-tech/framework-os-mcp-rs:build"], { cwd: this.repoRoot, ...orchestratorBudgetOpts() });
    }
    process.env.OS_HUB_CREDENTIAL_SIGN_IN = process.env.OS_HUB_CREDENTIAL_SIGN_IN ?? "1";
    process.env.OS_HUB_ADMIN_TOKEN = process.env.OS_HUB_ADMIN_TOKEN ?? "dev-local-hub-admin";
    const profiles: readonly LocalProfile[] = [
      ...LOCAL_HUB_DEVELOPMENT_PROFILES,
      ...(secureAdmin ? [LOCAL_HUB_ADMINISTRATOR_PROFILE] : []),
    ];
    await buildAdmittedCargoArtifactsV1(join(this.root,"Cargo.toml"),["--bin","os-hub"],this.repoRoot,{producer:"artifact",invocation:this.invocation,control:phaseControl,consume:verifyCapturedCargoArtifactsV1});
    return withRepositoryDevelopmentStateV1(this.invocation,phaseControl,(state,statePhase)=>withPublishedDevelopmentLocalHubHostV1(this.invocation,statePhase,state,async(host,context)=>{
    const {dataRoot}=context;
    let trustedCatalog = trustedBootstrapCurrent(dataRoot);
    if (!trustedCatalog) {
      await withMaterializedTrustedCatalogBundleV1(host,context.control,trustedBootstrapSelectPackages(LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES),async(receipt,actualPhase)=>{
      await validateAndPublishTrustedCandidate(host,actualPhase,receipt);
      trustedCatalog = trustedBootstrapCurrent(dataRoot);
      if (!trustedCatalog) throw new Error("trusted stdio+GIS candidate did not publish an exact current generation");
      });
    }
    const run = await startLocalHub(host,profiles,{
      port: Number(process.env[OS_HUB_PORT_ENV] ?? OS_HUB_PORT),
      ...(secureAdmin?{adminSubjects:[LOCAL_HUB_ADMINISTRATOR_SUBJECT]}:{}),
      capture: true,
      ...(process.env.OS_HUB_ADMIN_TOKEN?{adminToken:process.env.OS_HUB_ADMIN_TOKEN}:{}),
      credentialSignIn:true,
    });
    let relay: LocalBrowserRelay | undefined;
    let adminRelay: LocalAdminRelay | undefined;
    let ui: ChildProcess | undefined;
    let native: ChildProcess | undefined;
    let nativeWork: Promise<void> | undefined;
    let nativeSelection:Awaited<ReturnType<typeof import("../../🚀️local-bootstrap/🎯️native-selection/🟦️.ts").issueNativeDocumentSelectionV1>>|undefined;
    let nativeSurface:string|undefined;
    const nativeStop = new AbortController();
    const suiteStop = new AbortController();
    let mcp: ChildProcess | undefined;
    let mcpWork:Promise<void>|undefined;
    let mcpTerminal:ReturnType<typeof awaitMcpHubChildV1>|undefined;
    const mcpOperations={spawnChild:(launch:import("../../🔐️auth/📤️credential-delivery/🟦️.ts").CredentialChildLaunch)=>{const child=spawn(launch.executable,[...launch.args],{shell:false,env:launch.env,stdio:[...launch.stdio],cwd:launch.cwd});mcp=child;mcpTerminal=awaitMcpHubChildV1(child);if(suiteStop.signal.aborted)terminateOwnedChildTree(child);return child;},terminateChild:terminateOwnedChildTree};
    const stop = (): void => {
      suiteStop.abort();
      nativeStop.abort(Error("local Hub native child stopped"));
      for (const child of [ui, native, mcp]) if (child) terminateOwnedChildTree(child);
    };
    process.once("SIGINT", stop);
    process.once("SIGTERM", stop);
    try {
      await waitForReadiness(run);
      console.log(`[INFO] secure local hub ready at http://127.0.0.1:${run.port}`);
      if (secureNative) {
        const {runRunScript}=await import("../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/🟦️.ts");
        const {readNativeCallerAuthorityV1}=await import("../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts");
        let started!: (child:ChildProcess)=>void;
        const ready=new Promise<ChildProcess>(resolve=>{started=resolve;});
        nativeWork=withHandledScriptInvocationSignalV1(this.invocation,nativeStop.signal,async childInvocation=>runRunScript({root:this.root,repoRoot:this.repoRoot,invocation:childInvocation},[process.env.SEMIO_PLUGIN??"s",readNativeCallerAuthorityV1(childInvocation.capabilities).original.buildMode],async(binary,args,environment,cwd,control,mountedPlugins,generationBootstrap)=>{
          control.signal.throwIfAborted();
          const envelope=await issueLocalCredential(run,"developer","native");
          let child:ChildProcess;let terminal:Promise<void>|undefined;
          try{control.signal.throwIfAborted();let childArgs=args;
          if(nativeDocument){const {issueNativeDocumentSelectionV1}=await import("../../🚀️local-bootstrap/🎯️native-selection/🟦️.ts");const selection=await issueNativeDocumentSelectionV1(run,envelope,{...nativeDocument,mountedPlugins},control.signal,value=>{nativeSurface=value;});control.signal.throwIfAborted();const projected:string[]=[];for(let i=0;i<args.length;i++){if(args[i]==="--app"){i++;continue;}projected.push(args[i]!);}childArgs=[...projected,"--app",selection.appId,"--document-selection-json",JSON.stringify(selection)];nativeSelection=selection;}
          child=await deliverCredentialEnvelopeToChild(binary,childArgs,envelope,"native",`http://127.0.0.1:${run.port}`,environment,{
            spawnChild:launch=>{const spawned=spawn(launch.executable,[...launch.args],{shell:false,env:launch.env,stdio:[...launch.stdio],cwd:launch.cwd});terminal=awaitNativeHubChildV1(spawned,control);void terminal.catch(()=>{});return spawned;},
            terminateChild:terminateOwnedChildTree,
          },cwd,generationBootstrap);}catch(error){await terminal?.catch(()=>{});throw error;}finally{envelope.capability="";}
          if(!terminal)throw Error("Native child terminal owner required");native=child;started(child);
          await terminal;
        })).then(()=>{});
        void nativeWork.catch(()=>{});
        native=await Promise.race([ready,nativeWork.then(()=>{throw Error("Native launcher settled before child admission");})]);
        native.stdout?.pipe(process.stdout);
        native.stderr?.pipe(process.stderr);
        console.log("[INFO] secure native WGPU child started with an fd3 credential endpoint");
      }
      if (secureMcp) {
        const envelope = await issueLocalCredential(run, "developer", "mcp", secureNative ? 3 : 2);
        if(nativeDocument){try{
          if(!nativeSelection||!nativeSurface){envelope.capability="";throw Error("Exact authorized native selection required");}
          const {withSuiteDelegatedCredentialV1}=await import("../../🚀️local-bootstrap/🧰️mcp-process-support/delegated.ts");
          const {requireMcpBinary}=await import("@semio-tech/framework-os-mcp");
          let started!:(child:ChildProcess)=>void;const ready=new Promise<ChildProcess>(resolve=>{started=resolve;});
          mcpWork=withSuiteDelegatedCredentialV1(run,envelope,nativeSelection,nativeSurface,this.invocation,phaseControl,async(path)=>{
            if(suiteStop.signal.aborted)throw Error("secure suite stopped before delegated child admission");
            const child=spawn(requireMcpBinary(this.repoRoot,process.env),["stdio","--scopes","workspace.read,artifact.write","--hub",nativeSelection!.origin,"--space",nativeSelection!.spaceId,"--credential-file",path,"--no-bridge"],{cwd:this.repoRoot,env:sealedDirectChildEnvironment(process.env),shell:false,stdio:["pipe","pipe","pipe"]});
            mcp=child;mcpTerminal=awaitMcpHubChildV1(child);started(child);const result=await mcpTerminal;
            if(result.error)throw result.error;if(!suiteStop.signal.aborted&&(result.code!==0||result.signal!==null))throw Error(`secure MCP child exited with status ${result.code} signal ${result.signal}`);
          }).finally(()=>{envelope.capability="";});
          void mcpWork.catch(()=>{});mcp=await Promise.race([ready,mcpWork.then(()=>{throw Error("delegated MCP settled before child admission")})]);
        }catch(error){envelope.capability="";throw error;}}else{try{({ child: mcp } = await startMcpWorkspaceChild(this.repoRoot, run, envelope,process.env,mcpOperations));}finally{envelope.capability="";}}
        mcp.stdout?.pipe(process.stdout);
        mcp.stderr?.pipe(process.stderr);
        console.log("[INFO] secure MCP child started with an fd3 credential endpoint");
      }
      if (secureAdmin) {
        const envelope = await issueLocalCredential(run, "administrator", "admin-relay", secureSuite ? 5 : 2);
        const adminProof = randomBytes(32);
        const adminProofHex = adminProof.toString("hex");
        adminRelay = startLocalAdminRelay(`http://127.0.0.1:${run.port}`, envelope, adminProof);
        openExternalBrowser(`${adminRelay.url}/admin/#semio-admin=${adminProofHex}`);
        console.log(`[INFO] secure local admin starting at ${adminRelay.url}/admin/`);
      }
      if (secureSuite) {
        const uiPort = Number(process.env.S_OS_PORT ?? 6066);
        const uiOrigin = `http://127.0.0.1:${uiPort}`;
        const envelope = await issueLocalCredential(run, "developer", "react-relay", 4);
        relay = startLocalBrowserRelay(`http://127.0.0.1:${run.port}`, uiOrigin, envelope);
        const uiScript = join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts");
        ui = startToolV1(runtimeCommandNameV1(), [uiScript, "serve", "s", "react", "prototype"], {
          cwd: join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript"),
          env: { ...process.env, S_OS_PORT: String(uiPort), S_HUB_URL: `http://127.0.0.1:${run.port}`, S_LOCAL_RELAY_URL: relay.url, S_LOCAL_RELAY_SECRET: relay.secret.toString("hex"), SEMIO_PLUGIN: "s", SEMIO_RENDERER: "react" },
          shell: false,
          stdio: "inherit",
        });
        await waitForUiReadiness(uiOrigin, ui);
        const browserProof = relay.takeBrowserBootstrapProof();
        const browserProofHex = browserProof.toString("hex");
        browserProof.fill(0);
        openExternalBrowser(`${uiOrigin}/#semio-broker=${browserProofHex}`);
        console.log(`[INFO] secure local OS profile starting at ${uiOrigin}`);
      }
      await withLocalSessionBrokerV1(run,profiles,2+[secureNative,secureMcp,secureSuite,secureAdmin].filter(Boolean).length,undefined,async broker=>{
      console.log(`[INFO] local session broker for ${broker.record.profiles.join(",")} — every \`dev s\` row signs in through it`);
      await new Promise<void>((resolveExit, rejectExit) => {
        if(suiteStop.signal.aborted)resolveExit();else suiteStop.signal.addEventListener("abort",()=>resolveExit(),{once:true});
        void waitForLocalHubExitV1(run).then(result=>result.status===0&&result.signal===null?resolveExit():rejectExit(Error(`hub child exited with status ${result.status} signal ${result.signal}`)),rejectExit);
        ui?.once("exit", (code) => (code === 0 ? resolveExit() : rejectExit(new Error(`secure local UI child exited with status ${code}`))));
        if(nativeWork)void nativeWork.then(resolveExit,rejectExit);
        if(mcpWork)void mcpWork.then(resolveExit,rejectExit);else if(mcpTerminal)void mcpTerminal.then(result=>result.error?rejectExit(result.error):result.code===0&&result.signal===null?resolveExit():rejectExit(Error(`secure MCP child exited with status ${result.code} signal ${result.signal}`)),rejectExit);
      });
      });
    } finally {
      process.off("SIGINT", stop);
      process.off("SIGTERM", stop);
      const cleanup:unknown[]=[];
      for(const stopRelay of [()=>relay?.stop(),()=>adminRelay?.stop()])try{await stopRelay();}catch(error){cleanup.push(error);}
      for (const child of [ui, native, mcp]) if (child) try{terminateOwnedChildTree(child);}catch(error){cleanup.push(error);}
      nativeStop.abort(Error("local Hub native child retired"));
      await nativeWork?.catch(()=>{});
      try{await mcpWork;}catch(error){cleanup.push(error);}
      try{await retireMcpBeforeHubV1(mcpTerminal,()=>finishLocalHub(run));}catch(error){cleanup.push(error);}
      if(cleanup.length)throw new AggregateError(cleanup,"secure local Hub cleanup failed");
    }
    }));
  }
}
