import {scriptCompilerAdmissionControlV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
/** 🛠️ `dev` command family: playground, Storybook, time-travel, storybook-static and the MCP launchers.
 * @see 📜️script.ts
 */
import { readBuildMode } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
import { daemonBudgetOpts, runCmd } from "../../🏃️process/🟦️.ts";
import { resolveMcpBin } from "../../🚨️policy/🖥️cli/🟦️.ts";
import { Script, createIssuedResourceControlV1, createRequestedIssuedResourceControlV1, scriptInvocationEnvironment, scriptInvocationServiceCapacityV1, withScriptInvocationCapacityReadyV1, type ScriptCommand } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { inspectorServerV1 } from "./inspector.ts";
import { refuseDevV1, sayDevV1 } from "./📖️texts/🟦️.ts";
import type {HeldMcpCheckoutV1} from "../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/mcp-checkout.ts";

const REPO_MCP_PROFILE_ENV = "SEMIO_REPO_MCP_CLIENT";

/** 🚪️Gates the repo MCP client on the cached `repo-mcp:build` output instead of
 * rebuilding it inline — a continuous `dev` session must stay thin and consume cached deliverables. */
function requireRepoMcpBinary(root: string): string {
  const bin = resolveMcpBin(root);
  if (!existsSync(bin) || !statSync(bin).isFile()) throw new Error(`repo MCP client binary is missing at ${bin}; run: repo run repo-mcp:build`);
  return bin;
}

//#region 🔖️DevScript
export class DevScript extends Script {
  protected async runProcessMatrixChildV1(launch: Readonly<{digest:string;hubArgs:string[];artifactDirectory:string}>): Promise<void> {
    const {issueRepositoryScriptProvidersV1} = await import("../../🏃️process/🔌️providers/🟦️.ts");
    issueRepositoryScriptProvidersV1(process.env);
    const {withRetainedProcessMatrixChildV1} = await import("../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🟦️.ts");
    return withRetainedProcessMatrixChildV1(this.repoRoot, this.invocation, launch.hubArgs, launch.digest, launch.artifactDirectory);
  }

  protected async loadDevHubOwnerV1(): Promise<{ Owner: ScriptCommand; packageRoot: string }> {
    const {loadRootCommandOwnerV1} = await import("../🗂️registry/🟦️.ts");
    return loadRootCommandOwnerV1(this.repoRoot,"dev",["hub"]);
  }

  async run(segments: string[]): Promise<void> {
    if (segments[0] === "hub") {
      const argv = ["dev", ...segments];
      const {rootDevHubRequestV1} = await import("./🌱️birth/🌐️hub-request/🟦️.ts");
      if (!rootDevHubRequestV1(argv)) throw Error("usage: dev hub [loopback-url] [--packages plugin,plugin,…] [--source-cut[=<digest>]]");
      const {readOwnedBuildInvocationV1} = await import("../../🏗️build/📥️caller/🟦️.ts");
      const original = readOwnedBuildInvocationV1(this.repoRoot, this.invocation, argv);
      if (original.buildMode !== "release") throw Error("Hub requires the original release build mode");
      const {issueRepositoryScriptProvidersV1} = await import("../../🏃️process/🔌️providers/🟦️.ts");
      issueRepositoryScriptProvidersV1(process.env);
      const [{withRepositoryCacheStoreV1}, {withRepositoryCompilerRuntimeEntriesV1}] = await Promise.all([
        import("../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),
        import("../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts"),
      ]);
      const control = createIssuedResourceControlV1(this.invocation, "dev:hub:bootstrap", 0);
      return withRepositoryCompilerRuntimeEntriesV1(original.codeRoot, this.invocation, control, async () => {
        const {Owner,packageRoot} = await withRepositoryCacheStoreV1(this.repoRoot, "dependencies", this.invocation, control, (_dependencies, phase) =>
          withRepositoryCacheStoreV1(this.repoRoot, "products", this.invocation, phase, () => this.loadDevHubOwnerV1()),
        );
        return new Owner(packageRoot, this.repoRoot, this.invocation).run(segments.slice(1));
      });
    }
    if (segments[0] === "process-matrix") {
      const argv = ["dev", ...segments];
      const [{readOwnedBuildInvocationV1}, {rootDevProcessMatrixLaunchV1}] = await Promise.all([
        import("../../🏗️build/📥️caller/🟦️.ts"),
        import("./🌱️birth/🟦️.ts"),
      ]);
      const launch = rootDevProcessMatrixLaunchV1(this.repoRoot, argv, readOwnedBuildInvocationV1(this.repoRoot, this.invocation, argv) as Parameters<typeof rootDevProcessMatrixLaunchV1>[2]);
      return this.runProcessMatrixChildV1(launch);
    }
    if (segments[0] === "playground") {
      const argv = ["dev", ...segments];
      const { rootDevPlaygroundRequestV1 } = await import("./🌱️birth/📨️playground-request/🟦️.ts");
      const request = rootDevPlaygroundRequestV1(argv);
      if (!request) throw Error("usage: dev playground <variant> <react|wgpu|native> <prototype|release> [--published-emitter <binary:receipt:index>] [--source-cut]");
      const { readNativeCallerAuthorityV1 } = await import("../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts");
      const workspace = readNativeCallerAuthorityV1(this.invocation.capabilities).repositoryRoot;
      const { readOwnedBuildInvocationV1 } = await import("../../🏗️build/📥️caller/🟦️.ts");
      const original = readOwnedBuildInvocationV1(workspace, this.invocation, argv);
      if (original.buildMode !== request.profile) throw Error("Playground profile must match the original native request");
      const { issueRepositoryScriptProvidersV1 } = await import("../../🏃️process/🔌️providers/🟦️.ts");
      issueRepositoryScriptProvidersV1(process.env);
      const [{ withRepositoryCacheStoreV1 }, { withRepositoryCompilerRuntimeEntriesV1 }] = await Promise.all([
        import("../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts"),
        import("../../🏗️build/📥️source/🔏️closure/🚪️command/🔌️runtime/🟦️.ts"),
      ]);
      const control = createIssuedResourceControlV1(this.invocation, "dev:playground:bootstrap", 0);
      if (request.sourceCut && resolve(this.implementationRoot) === resolve(workspace)) {
        const { preflightExistingRepositoryCompilerV1 } = await import("../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📥️preflight.ts");
        await preflightExistingRepositoryCompilerV1(workspace, this.invocation, control);
      }
      return withRepositoryCompilerRuntimeEntriesV1(original.codeRoot, this.invocation, control, async () => {
        if (request.sourceCut) {
          if (resolve(this.implementationRoot) === resolve(workspace)) {
            const {withPreparedPlaygroundCutChildV1} = await import("./🎮️playground/📸️prepared/🟦️.ts");
            return withPreparedPlaygroundCutChildV1(workspace, this.invocation, argv, control, {stdout:process.stdout,stderr:process.stderr});
          }
          const {rootReceivedPlaygroundV1} = await import("./📸️cut/🚪️entry/🟦️.ts");
          const received = rootReceivedPlaygroundV1(this.invocation);
          if (!received || received.root !== resolve(this.implementationRoot) || received.workspace !== workspace) throw refuseDevV1("invalid","dev.exact-received-playground-execution-root-required");
          if (request.renderer === "wgpu") {
            const {serveReceivedWgpuPlaygroundV1} = await import("./🎮️playground/🟦️.ts");
            return serveReceivedWgpuPlaygroundV1(workspace, this.invocation, request.variant, request.profile, received.cut, received.control);
          }
          const {ServeScript} = await import("../../../../../💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts");
          const project = join(received.root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript");
          return new ServeScript(project, workspace, this.invocation).runWithReceivedPlaygroundV1([request.variant,request.renderer,request.profile], received.cut, received.control);
        }
        if (resolve(this.repoRoot) !== resolve(workspace)) throw refuseDevV1("invalid","dev.original-live-playground-workspace-required");
        const { serveRootPlaygroundV1 } = await withRepositoryCacheStoreV1(this.repoRoot, "dependencies", this.invocation, control, (_dependencies, phase) =>
          withRepositoryCacheStoreV1(this.repoRoot, "products", this.invocation, phase, () => import("./🎮️playground/🟦️.ts")),
        );
        return request.renderer === "react" && !request.serveExisting
          ? serveRootPlaygroundV1(this.repoRoot, this.invocation, argv)
          : withScriptInvocationCapacityReadyV1(this.invocation,()=>serveRootPlaygroundV1(this.repoRoot, this.invocation, argv));
      });
    }
    if (segments[0] === "time-travel") {
      const { issueRepositoryScriptProvidersV1 } = await import("../../🏃️process/🔌️providers/🟦️.ts");
      issueRepositoryScriptProvidersV1(process.env);
      const { runTimeTravelCli } = await import("../../../../../💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️time-travel/🟦️.ts");
      await runTimeTravelCli(this.invocation, this.repoRoot, join(this.repoRoot, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🤖️generated/🧪️time-travel"), segments.slice(1));
      return;
    }
    if (segments[0] === "storybook") {
      await this.runStorybook(segments.slice(1));
      return;
    }
    if (segments[0] === "storybook-static") {
      await this.runStorybookStatic();
      return;
    }
    if (segments[0] === "mcp") {
      await this.runMcp(segments.slice(1));
      return;
    }
    sayDevV1("dev.dev-unknown-route-expected-hub-playground-storybook",{detail:JSON.stringify(segments.join(" "))},"error");
    process.exit(1);
  }

  /** 🔖️ Splits storybook arguments into the scope list and the pass-through arguments. A single scope argument may itself be a comma-list of top-level scopes (`"ui,framework/os"`); several space-separated arguments keep the slash-join of hierarchical scopes (`"framework" "os"` gives `"framework/os"`). */
  private async parseStorybookSegments(segments: string[]): Promise<{ scope: string; args: string[] }> {
    const scopeSegments: string[] = [];
    const args: string[] = [];
    let parsingScope = true;
    for (const segment of segments) {
      if (parsingScope && segment !== "--" && !segment.startsWith("-")) {
        scopeSegments.push(segment);
        continue;
      }
      parsingScope = false;
      if (segment !== "--") args.push(segment);
    }
    const scope = scopeSegments.length === 1 && scopeSegments[0]!.includes(",") ? scopeSegments[0]! : scopeSegments.join("/");
    const scopeIds = scope
      ? scope
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean)
      : [];
    for (const id of scopeIds) {
      if (!/^[a-z0-9][a-z0-9/-]*$/i.test(id)) {
        throw refuseDevV1("invalid","dev.dev-storybook-invalid-scope",{detail:JSON.stringify(id)});
      }
    }
    if (scopeIds.length > 0) {
      try {
        const { resolveActiveScopes } = await import("../../../../../../../.storybook/📖️stories/🧭️coordination/🟦️.ts");
        resolveActiveScopes(scopeIds.join(","));
      } catch (error) {
        throw Error(error instanceof Error ? `[dev.storybook] ${error.message}` : String(error));
      }
    }
    return { scope: scopeIds.join(","), args };
  }

  private async runStorybook(extra: string[]): Promise<void> {
    const storybook = await this.parseStorybookSegments(extra);
    const {serveRepositoryStorybookV1}=await import("../../🏗️build/📖️storybook/🏃️execution/🟦️.ts");
    await serveRepositoryStorybookV1(this.root,storybook.scope,storybook.args,this.invocation);
  }

  private async runStorybookStatic():Promise<void>{
    const {serveRepositoryStorybookArtifactV1}=await import("../../🏗️build/📖️storybook/🏃️execution/🟦️.ts");await serveRepositoryStorybookArtifactV1(this.root,readBuildMode(process.env.SEMIO_BUILD_MODE),process.env.STORYBOOK_SCOPE??"",this.invocation);
  }

  private async runMcp(segments: string[]): Promise<void> {
    const a = segments[0];
    if (a === "stdio") {
      const rest = segments.slice(1);
      if ((rest[0] ?? "").trim().toLowerCase() === "os") {
        await this.runMcpOs(rest.slice(1));
        return;
      }
      this.runMcpStdioRepo(rest);
      return;
    }
    const server = inspectorServerV1(segments);
    if (a !== undefined && !server) {
      sayDevV1("dev.dev-unknown-mcp-route-expected-stdio-repo",{detail:JSON.stringify(segments.join(" "))},"error");
      process.exit(1);
    }
    const host = process.env.DEVCONTAINER === "true" ? "0.0.0.0" : "127.0.0.1";
    if (server === "semio") {
      const config = JSON.parse(readFileSync(join(this.root, ".mcp.json"), "utf8")).mcpServers.semio;
      if (config.type !== "stdio" || typeof config.command !== "string" || !Array.isArray(config.args) || !config.args.every((arg: unknown) => typeof arg === "string")) throw Error("Invalid semio MCP configuration");
      const command = process.platform === "win32" && config.command === "repo" ? Bun.which("repo.exe") : config.command;
      if (!command) throw Error("repo.exe is required on Windows");
      runCmd(process.execPath, ["x", "@modelcontextprotocol/inspector@2.19.0", "--web", "--", command, ...config.args], {
        cwd: this.root,
        env: { ...process.env, ...config.env, HOST: host },
        ...daemonBudgetOpts(),
      });
      return;
    }
    if (server === "repo") {
      runCmd(process.execPath, ["x", "@modelcontextprotocol/inspector", "--config", ".mcp.json", "--server", "repo"], {
        cwd: this.root,
        env: { ...process.env, HOST: host },
        ...daemonBudgetOpts(),
      });
      return;
    }
    runCmd(process.execPath, ["x", "@modelcontextprotocol/inspector"], { cwd: this.root, ...daemonBudgetOpts() });
  }

  /** 🌉️ Runs the `semio-os` MCP gateway (`semio-os-mcp`) over stdio, which is what `.mcp.json` launches.
   * Streamable HTTP is the dashboard tool `tool:workspace/os-mcp-http` (build task `@semio-tech/framework-os-mcp-rs:dev`).
   * Extra argv passes straight through to the binary (`--folder`, `--hub`, `--principal`, `--scopes`, `--auto-approve`, …). */
  private async runMcpOs(extra: string[]): Promise<void> {
    const { isMcpBinaryStagingTargetV1,mcpStagingTargetV1 } = await import("../../../../../💻️os/🔨️modules/🌉️mcp/📦️binary/🎯️staging/🟦️.ts");
    const { servePublishedMcpStdioV1, createMcpPublicationProbeV1, takeWarmMcpPreludeV1, takeMcpPluginCatalog, stageMcpBinaryAsync, buildMcpArtifactV1, prepareMcpGeneratedSourcesV1, withPreparedMcpArtifactSourcesV1, withHeldMcpCheckoutV1, requireHeldMcpCheckoutV1, MCP_MANIFEST_REL } = await import("../../../../../💻️os/🔨️modules/🌉️mcp/📦️packages/🟦️typescript/🟦️.ts");
    const {withHandledScriptInvocationSignalV1,withScriptInvocationSignalV1,withContainedScriptInvocationV1,withContainedIssuedResourceControlV1} = await import("../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
    const nativeReply=takeWarmMcpPreludeV1(process.stdin);
    const catalog = takeMcpPluginCatalog(extra, this.root), stopped = new AbortController();
    const result = await withHandledScriptInvocationSignalV1(this.invocation,stopped.signal,async invocation=>{
      const control = createIssuedResourceControlV1(invocation, "dev:mcp:stdio", 0);
      const {buildMode,sourceRoot}=invocation.capabilities as {buildMode?:unknown;sourceRoot?:unknown};
      const mode=readBuildMode(buildMode??"prototype");
      const {projectOwnedBuildChildEnvironmentV1} = await import("../../🏗️build/📥️caller/📤️child/🟦️.ts");
      const [{ ensureRootDependenciesV1 }, { rootCommandRegistryV1 }] = await Promise.all([import("../🗂️registry/🥾️provision/🟦️.ts"), import("../🗂️registry/🟦️.ts")]);
      const { withMcpBuildCapacityV1, withMcpStagingPrerequisiteV1, mcpBuildChildEnvironmentV1, mcpStagingAdmissionKeyV1 } = await import("../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🟦️.ts");
      const withPrerequisite = <T>(signal: AbortSignal, stage: () => Promise<T>) => withMcpStagingPrerequisiteV1(process.env, signal,
        (environment, active) => ensureRootDependenciesV1(this.root, rootCommandRegistryV1(), "dev", active, environment), stage);
      const prepareCompiler=async(active:AbortSignal):Promise<void>=>{
        if(process.platform==="darwin"){
          const prepared=await withContainedScriptInvocationV1(invocation,async inner=>{
            const control=scriptCompilerAdmissionControlV1(inner,"dev:mcp:compiler-substrate",0,active);
            const [{requireDarwinRustBirthAuthorityV1},{provisionDarwinCompilerSubstrateV1}]=await Promise.all([
              import("../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🎟️authority.ts"),
              import("../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️birth/🛠️setup.ts"),
            ]);
            const root=requireDarwinRustBirthAuthorityV1(inner,control);
            if(resolve(root)!==resolve(this.root))throw Error("Exact MCP compiler substrate checkout required");
            const {repositoryFundedDarwinCompilerPlacementV1,repositoryFundedDarwinCompilerPresentV1}=await import("../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts");
            const {runMcpCompilerBirthV1}=await import("./mcp-compiler-birth.ts");
            await runMcpCompilerBirthV1(control.signal,()=>repositoryFundedDarwinCompilerPresentV1(repositoryFundedDarwinCompilerPlacementV1(root)),async()=>{
              const {gateConsentBlockedV1,refuseConsentBlockedV1}=await import("../../🏗️build/🏡️resident/🔐️consent/🚧️blocked/🟨️.mjs");
              const gated=await gateConsentBlockedV1(root,{door:"cli",commandTree:true,environment:process.env});
              if(gated.fault!==undefined)throw refuseConsentBlockedV1(gated.fault);
            },()=>provisionDarwinCompilerSubstrateV1(inner,control));
          });
          if(prepared.status==="failed")throw prepared.error;
          active.throwIfAborted();
        }
        active.throwIfAborted();
      };
      const stage = async (target: string, progress: (line: string) => void, signal: AbortSignal, checkout?:HeldMcpCheckoutV1): Promise<number> => {
        if (isMcpBinaryStagingTargetV1(target)) {
          if(checkout){
            const phase=createRequestedIssuedResourceControlV1(control,0,signal),cut=requireHeldMcpCheckoutV1(checkout,invocation,phase);
            await withMcpBuildCapacityV1(`mcp staging ${target}`,signal,progress,async()=>{
              const built=await withContainedIssuedResourceControlV1(phase,attempt=>buildMcpArtifactV1(this.root,invocation,attempt,progress,{checkout}));
              if(built.status==="failed")throw built.error;
            },{exclusiveKey:mcpStagingAdmissionKeyV1(resolve(cut.sourceRoot,MCP_MANIFEST_REL),mode),invocation});
            return 0;
          }
          const [{mcpPreparationKeyV1,runMcpPreparationFlightV1},{mcpPreparationEnvironmentV1,mcpPreparationIdentityV1},{runScheduledInvocationV1},{admittedMcpIdentityV1,boundedMcpIdentityV1,mcpIdentityBudgetV1}] = await Promise.all([
            import("../../../../../💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/flight.ts"),
            import("./mcp-identity.ts"),
            import("../../🏗️build/🧭️invocation/🗓️schedule/🟦️.ts"),
            import("./mcp-identity-timeout.ts"),
          ]);
          const manifest=resolve(this.root,MCP_MANIFEST_REL), identityEnvironment=mcpPreparationEnvironmentV1(process.env);
          const probeKey=identityEnvironment===undefined?undefined:mcpPreparationKeyV1(resolve(this.root),manifest,mode,"source-probe",process.execPath,identityEnvironment);
          const identity=async():Promise<string|undefined>=>{
            if(probeKey===undefined)return undefined;
            const maximum=mcpIdentityBudgetV1.admissionMilliseconds+mcpIdentityBudgetV1.computeMilliseconds;
            return boundedMcpIdentityV1(signal,maximum,async deadline=>{
              const result=await runScheduledInvocationV1({args:["mcp-source-identity",manifest,mode],fingerprint:probeKey,workspace:this.root,environment:{...process.env},write:progress,signal:deadline,
                work:async context=>{
                  const active=AbortSignal.any([deadline,context.signal]);
                  const value=await admittedMcpIdentityV1(active,mcpIdentityBudgetV1,
                    (queued,body)=>withMcpBuildCapacityV1("mcp source identity",queued,progress,body,{exclusiveKey:mcpStagingAdmissionKeyV1(manifest,mode),invocation}),
                    owned=>mcpPreparationIdentityV1(this.root,mode,scriptInvocationEnvironment(invocation,process.env),owned));
                  return {output:value??""};
                }});
              if(result.exit!=="ok"){deadline.throwIfAborted();throw Error("MCP source identity "+result.exit);}
              return result.output||undefined;
            });
          };
          await runMcpPreparationFlightV1(identity,async (key,work,waiter) => {
            const result=await runScheduledInvocationV1({args:["mcp-native-preparation",manifest,mode],fingerprint:key,workspace:this.root,environment:{...process.env},write:progress,signal:waiter,work:async context=>{await work(context.signal);}});
            if(result.exit!=="ok"){waiter.throwIfAborted();throw Error("MCP artifact preparation "+result.exit);}
          },async scheduled => {
            const active=AbortSignal.any([signal,scheduled]);
            await withPrerequisite(active,async()=>{
              await prepareCompiler(active);
              return withMcpBuildCapacityV1(`mcp staging ${target}`,active,progress,async()=>{
                progress("[semio-os-mcp] building the owned native publication");
                const built=await withContainedScriptInvocationV1(invocation,inner=>buildMcpArtifactV1(this.root,inner,scriptCompilerAdmissionControlV1(inner,"dev:mcp:build",0,active),progress));
                if(built.status==="failed")throw built.error;
              },{exclusiveKey:mcpStagingAdmissionKeyV1(manifest,mode),invocation});
            });
          },signal,progress);
          return 0;
        }
        const {tryStageMcpCatalogV1}=await import("./mcp-catalog-stage.ts");
        const direct=await tryStageMcpCatalogV1({workspace:this.root,configured:catalog.env.SEMIO_PLUGIN_CATALOG,target,catalogTarget:catalog.target,mode,held:checkout!==undefined||sourceRoot!==undefined,signal},{
          provider:async(workspace,configured)=>(await import("./🎮️playground/🗂️catalog/🏭️provider/🟦️.ts")).findPlaygroundCatalogProviderV1(workspace,configured),
          stage:()=>withPrerequisite(signal,async()=>{
            const result=await withContainedScriptInvocationV1(invocation,inner=>withScriptInvocationSignalV1(inner,signal,async active=>{
              progress("[semio-os-mcp] staging the declared catalog");
              const {runPlaygroundStageV1}=await import("./🎮️playground/🧱️stages/🟦️.ts");
              return (await runPlaygroundStageV1(this.root,"catalog",{},{invocation:active,environment:catalog.env,diagnosticIO:true})).root;
            }));
            if(result.status==="failed")throw result.error;
            return result.value;
          }),
        });
        if(direct)return 0;
        return withPrerequisite(signal,async()=>{
          const phase = createRequestedIssuedResourceControlV1(control,0,signal);
          const environment = mcpBuildChildEnvironmentV1(await projectOwnedBuildChildEnvironmentV1(this.root, ["run", target, "--output=stream"], invocation, phase));
          return stageMcpBinaryAsync(this.root, progress, signal, target, environment);
        });
      };
      const launchEnvironment = scriptInvocationEnvironment(invocation, { ...process.env, ...catalog.env });
      const prepareCheckout=mode==="release"&&!launchEnvironment.SEMIO_OS_MCP_BIN&&sourceRoot===undefined
        ?async(progress:(line:string)=>void,signal:AbortSignal,consume:(checkout:HeldMcpCheckoutV1)=>Promise<void>)=>{
          if(catalog.target){
            const status=await stage(mcpStagingTargetV1(catalog.target,mode),progress,signal);
            if(status!==0)throw Error(`MCP catalog staging exited with status ${status}`);
          }
          const checkout=await withPrerequisite(signal,async()=>{
            await prepareCompiler(signal);
            const [{captureCheckoutSnapshotV1,checkoutSnapshotBaseV1},{createSnapshotDiskGuardV1},{admitBuildDiskV1}]=await Promise.all([
              import("../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts"),
              import("../../🏗️build/🌡️host-capacity/💽️disk/📸️capture/🟦️.ts"),
              import("../../🏗️build/🌡️host-capacity/💽️disk/🟦️.ts"),
            ]);
            const phase=createRequestedIssuedResourceControlV1(control,0,signal);
            await prepareMcpGeneratedSourcesV1(this.root,invocation,phase);
            return withMcpBuildCapacityV1("mcp source snapshot",signal,progress,async()=>{
              const guardWrite=createSnapshotDiskGuardV1(this.root,checkoutSnapshotBaseV1(this.root), (kind,path):never=>{
                throw Error(kind==="volume-unreadable"?`MCP snapshot volume could not be measured at ${path}`:"MCP source snapshot reached the disk hard watermark");
              });
              guardWrite(0,0);
              const relief=await admitBuildDiskV1(scriptInvocationEnvironment(invocation,process.env),{workspace:this.root,signal,heavy:true,write:progress});
              try{
                return await withPreparedMcpArtifactSourcesV1(this.root,invocation,phase,preparation=>captureCheckoutSnapshotV1({
                  workspace:this.root,signal:preparation.signal,settle:false,guardWrite,onProgress:event=>progress(event.text),onEvent:progress,
                }));
              }
              finally{await relief();}
            },{exclusiveKey:mcpStagingAdmissionKeyV1(resolve(this.root,MCP_MANIFEST_REL),mode),invocation});
          });
          return withHeldMcpCheckoutV1(this.root,invocation,control,checkout.root,consume);
        }:undefined;
      return servePublishedMcpStdioV1(this.root, catalog.args, invocation, control, launchEnvironment, catalog.target, stage,reason=>stopped.abort(reason), createMcpPublicationProbeV1(launchEnvironment),undefined,nativeReply,scriptInvocationServiceCapacityV1(invocation),prepareCheckout,async(checkout,selection,progress,signal)=>{
        const {launchHeldMcpComponentModelV1}=await import("./📸️cut/🌱️bootstrap/🟦️.ts");
        const phase=createRequestedIssuedResourceControlV1(control,0,signal),cut=requireHeldMcpCheckoutV1(checkout,invocation,phase);
        const target=mcpStagingAdmissionKeyV1(resolve(cut.sourceRoot,selection.request.cratePath,"Cargo.toml"),cut.mode);
        await withMcpBuildCapacityV1(`mcp component model ${selection.request.pluginId}`,signal,progress,()=>launchHeldMcpComponentModelV1(invocation,phase,checkout,selection),{exclusiveKey:target,invocation});
      },async(selection,progress,signal)=>{
        const {stageLiveMcpModelV1}=await import("./mcp-live-model.ts");
        const configured=launchEnvironment.SEMIO_PLUGIN_CATALOG,catalogRoot=configured===undefined?undefined:resolve(this.root,configured);
        await withPrerequisite(signal,async()=>{
          const result=await withContainedScriptInvocationV1(invocation,inner=>withScriptInvocationSignalV1(inner,signal,async active=>{
            const {runPlaygroundStageV1}=await import("./🎮️playground/🧱️stages/🟦️.ts");
            const context={invocation:active,environment:catalog.env,diagnosticIO:true};
            await stageLiveMcpModelV1({workspace:this.root,catalogRoot,selection,mode,signal},{
              generated:async variant=>(await runPlaygroundStageV1(this.root,"generated",{variant,scan:"all",...catalogRoot===undefined?{}:{configured:catalogRoot}},context)).generated,
              model:async request=>{progress(`[semio-os-mcp] staging model ${selection.pluginId}`);await runPlaygroundStageV1(this.root,"model-passes",request,context);},
            });
          }));
          if(result.status==="failed")throw result.error;
        });
      });
    });
    process.exitCode = result.status === "completed" ? result.value : 0;
  }

  private runMcpStdioRepo(slugs: string[]): void {
    if (slugs.length > 1) {
      sayDevV1("dev.dev-dev-mcp-stdio-accepts-one-repo",{},"error");
      process.exit(1);
    }
    const profile = (slugs[0] ?? "client").trim().toLowerCase();
    const bin = requireRepoMcpBinary(this.root);
    runCmd(bin, ["mcp"], { cwd: this.root, ...daemonBudgetOpts({ GOWORK: join(this.root, "go.work"), [REPO_MCP_PROFILE_ENV]: profile }) });
  }
}

//#endregion 🔖️DevScript
