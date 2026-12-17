import {advanceScriptInvocation,checkScriptInvocation,type ScriptInvocation} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { isAbsolute, join, posix } from "node:path";
import { spawnSync, type SpawnSyncReturns } from "node:child_process";
import { createHash } from "node:crypto";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import imagePolicy from "../../🧬️schema/🔣️.json" with {type:"json"};
import imageFixture from "../🧫️fixtures/🚀️runtime-bootstrap/🔣️.json" with {type:"json"};

/** 🐳️ The devcontainer fields this bootstrap contract reads. */
interface DevcontainerConfig {
  readonly workspaceFolder: string;
  readonly remoteUser: string;
  readonly mounts: readonly string[];
  readonly onCreateCommand: readonly string[];
  readonly hostRequirements: { readonly storage: string };
  readonly containerEnv: Readonly<Record<string, string>>;
  readonly postCreateCommand: readonly string[];
  readonly features: Readonly<Record<string, { readonly version?: string; readonly moby?: boolean }>>;
  readonly forwardPorts: readonly number[];
  readonly portsAttributes: Readonly<Record<string, { readonly label: string }>>;
}

/** 🚪️ One dashboard command whose server the devcontainer forwards: a target or tool ready port of a project manifest, or a port of the generated playground catalog. */
interface ForwardedCommand {
  readonly label: string;
  readonly manifest?: string;
  readonly target?: string;
  readonly tool?: string;
  readonly command?: readonly string[];
  readonly playground?: string;
  readonly surface?: "react" | "wgpu";
  readonly slot?: number;
}

interface ProjectManifest {
  readonly targets?: Readonly<Record<string, { readonly metadata?: { readonly semio?: { readonly dashboard?: { readonly ready?: { readonly port?: number } } } } }>>;
  readonly metadata?: { readonly semio?: { readonly dashboard?: { readonly tools?: readonly { readonly id: string; readonly command?: readonly string[]; readonly ready?: { readonly port?: number } }[] } } };
}

interface PlaygroundRow {
  readonly variant: string;
  readonly ports: Readonly<Record<"react" | "wgpu", number>>;
  readonly userPorts?: Readonly<Record<"react" | "wgpu", readonly number[]>>;
}

/** 📌️ Verifies the pinned OCI index and the exact apt instruction's failure boundaries. */
export function testContainerBaseImageV1(dockerfile:string):void{
  const index=readFileSync(new URL("../🧫️fixtures/🚀️runtime-bootstrap/oci-index.json",import.meta.url));
  const digest=createHash("sha256").update(index).digest("hex");
  assert.equal(dockerfile.match(/^FROM .+$/m)?.[0],`FROM ${imageFixture.baseImage.tag}@sha256:${digest}`);
  const database=new Database(":memory:");
  try{
    const platforms=database.query("SELECT json_extract(value,'$.platform.architecture') arch,json_extract(value,'$.digest') digest FROM json_each(json_extract(?1,'$.manifests')) WHERE json_extract(value,'$.platform.os')='linux' ORDER BY arch").all(index.toString()) as {arch:string;digest:string}[];
    assert.deepEqual(platforms,Object.entries(imageFixture.baseImage.platforms).map(([arch,digest])=>({arch,digest})));
  }finally{database.close();}
  const apt=dockerfile.match(/^RUN apt-get [\s\S]*?(?=\r?\n\r?\n)/m)?.[0].slice(4);
  assert.ok(apt);
  assert.match(apt,/^apt-get -o Acquire::Retries=3 --error-on=any update/);
  assert.match(apt,/&& apt-get -o Acquire::Retries=3 install -y --no-install-recommends/);
  const validate=new Ajv({strict:true}).compile(imagePolicy.$defs.DevcontainerAptCase);
  for(const row of imageFixture.aptCases){
    assert.ok(validate(row),JSON.stringify(validate.errors));
    if(process.platform==="win32")continue;
    const commands:string=`
apt_get() {
  case " $* " in
    *" update "*) printf '%s\\n' update; return "$UPDATE_STATUS";;
    *" install "*) printf '%s\\n' install; return "$INSTALL_STATUS";;
    *" clean "*) printf '%s\\n' clean;;
    *) return 42;;
  esac
}
rm() { printf '%s\\n' remove-indexes; }
${apt.replaceAll("apt-get","apt_get")}
`;
    const result:SpawnSyncReturns<string>=spawnSync("sh",["-ec",commands],{encoding:"utf8",env:{PATH:"/usr/bin:/bin",UPDATE_STATUS:String(row.update),INSTALL_STATUS:String(row.install)},timeout:5000});
    assert.equal(result.status,row.status,result.stderr);
    assert.deepEqual(result.stdout.trim().split("\n"),row.commands);
  }
}

/** 🧾️ Cargo declarations retain their authored TOML field names until listener projection. */
interface PlaygroundSourceRow {
 readonly variant:string;
 readonly ports:Readonly<Record<"react"|"wgpu",number>>;
 readonly user_ports?:Readonly<Record<"react"|"wgpu",readonly number[]>>;
}

/** 🎮️ Reads declared listener ports before any compiled catalog publication under the same original invocation. */
export async function containerPlaygroundDeclarationsV1(workspace:string,invocation:ScriptInvocation):Promise<readonly PlaygroundRow[]>{
 checkScriptInvocation(invocation);const {cacheInternals,libraryBootstrap}=await import("../../../../../🏗️build/🕸️graph/📥️inference/🟨️.mjs");await libraryBootstrap;checkScriptInvocation(invocation);
 const control={check:()=>checkScriptInvocation(invocation),advance:(stage:string)=>advanceScriptInvocation(invocation,"container-bootstrap:"+stage,"running")},contributions=await cacheInternals.workspaceCatalogBuildContributionsV1(workspace),manifests=await cacheInternals.walkCargoTomlControlledV1(workspace,control),declared=cacheInternals.collectPlaygroundCatalog(manifests,workspace,contributions) as unknown as readonly PlaygroundSourceRow[],independent:PlaygroundSourceRow[]=[],require=createRequire(import.meta.url);
 let visited=0;for(const manifest of manifests){if(!contributions.some(contribution=>contribution.publication.contributions.some(owner=>owner.packageRoots.some(root=>manifest.startsWith(root+"/")))))continue;if(++visited%16===0)await control.advance("manifest-oracle");control.check();const parsed=require("@iarna/toml").parse(readFileSync(join(workspace,manifest),"utf8")),metadata=parsed.package?.metadata;if(metadata?.component?.package&&["plugin","extension"].includes(metadata.semio?.["component-kind"]))independent.push(...(metadata.semio.playground??[]));}
 const ports=(rows:readonly PlaygroundSourceRow[]):PlaygroundRow[]=>rows.map(row=>({variant:row.variant,ports:row.ports,...(row.user_ports===undefined?{}:{userPorts:row.user_ports})})),catalog=ports(declared);assert.deepEqual(catalog,ports(independent),"Declared container listeners must agree with the independent TOML reader");assert.equal(new Set(catalog.map(row=>row.variant)).size,catalog.length,"Declared playground variants must be unique");await control.advance("listeners-received");return catalog;
}

/** 🚀️ Verifies the image's pinned runtime acquisition before application dependency synchronization, and that every named
 * volume nested in the checkout is private to that checkout (`${devcontainerId}`: two clones with the same folder name must
 * not share installed dependency generations or build caches) and, created root-owned by Docker, is handed to the remote user before
 * `postCreateCommand` installs into it. https://containers.dev/implementors/json_reference/#variables-in-devcontainerjson
 * https://code.visualstudio.com/remote/advancedcontainers/improve-performance#_use-a-targeted-named-volume */
export async function testContainerRuntimeBootstrap(workspace: string,invocation:ScriptInvocation): Promise<void> {
  const require = createRequire(import.meta.url), fixture = JSON.parse(readFileSync(join(import.meta.dir, "../🧫️fixtures/🚀️runtime-bootstrap/🔣️.json"), "utf8"));
  const dockerfile = readFileSync(join(workspace, ".devcontainer/Dockerfile"), "utf8"), configSource = readFileSync(join(workspace, ".devcontainer/devcontainer.json"), "utf8");
  testContainerBaseImageV1(dockerfile);
  const config = Bun.JSONC.parse(configSource) as DevcontainerConfig;
  assert.deepEqual(Bun.JSONC.parse(configSource), require("jsonc-parser").parse(configSource));
  assert.deepEqual(config.postCreateCommand, fixture.postCreateCommand);
  assert.equal(dockerfile.includes('exec bun run --cwd /workspaces/semio dashboard'), false, "The container has no second dashboard launcher");
  const bootstrap = readFileSync(join(workspace, fixture.postCreateCommand[1]), "utf8"), ownedBootstrap = bootstrap.match(/^repo_bootstrap\(\) \{[\s\S]*?^\}/m)?.[0];
  assert.ok(ownedBootstrap, "The cold lifecycle uses the owned native installer boundary");
  const bootstrapStages = ["installer", "help", "setup", "debugger"];
  for (const row of fixture.bootstrapCases) {
    const cutoff = row.failAt === null ? bootstrapStages.length : bootstrapStages.indexOf(row.failAt) + 1;
    assert.deepEqual(row.expectedCalls, require("lodash").take(bootstrapStages, cutoff), row.id);
    assert.equal(row.expectedStatus, row.failAt === null || row.failAt === "debugger" ? 0 : 1, row.id);
    if (process.platform === "win32") continue;
    const recording: string = [
      "set -eu", "exec 3>&1", "native_available=$NATIVE_INITIAL",
      "log() { :; }",
      "bun() { return 92; }",
      "repo() { if [ \"$*\" = \"run repo-mcp:install\" ]; then printf 'installer\\n' >&3; [ \"$FAIL_AT\" != installer ] || return 9; native_available=1; return 0; fi; [ \"$native_available\" = 1 ] || return 91; case \"$*\" in --help) phase=help;; 'run workspace:setup') phase=setup;; 'run @semio-tech/repo-developer-tools:setup-debugger') phase=debugger;; *) return 93;; esac; printf '%s\\n' \"$phase\" >&3; [ \"$FAIL_AT\" != \"$phase\" ]; }",
      ownedBootstrap, "repo_bootstrap",
    ].join("\n");
    const answer = spawnSync("bash", ["-c", recording], { cwd: workspace, env: { ...process.env, REPO_ROOT: workspace, LOCAL_BIN: "/owned-native-test-bin", SKIP_REPO_BOOTSTRAP: "0", NATIVE_INITIAL: row.nativePresent ? "1" : "0", FAIL_AT: row.failAt ?? "" }, encoding: "utf8", timeout: 5000 });
    assert.equal(answer.status, row.expectedStatus, row.id + ": " + answer.stderr);
    assert.deepEqual(answer.stdout.trim().split("\n"), row.expectedCalls, row.id);
  }
  const nestedMounts = (mounts: readonly Readonly<Record<string, string>>[]) => mounts.filter((mount) => mount.type === "volume" && mount.target!.startsWith("${containerWorkspaceFolder}/"));
  const nested = (mounts: readonly Readonly<Record<string, string>>[]) => nestedMounts(mounts).map((mount) => mount.target!.replace("${containerWorkspaceFolder}", config.workspaceFolder));
  const parsedMounts = config.mounts.map((mount) => Object.fromEntries(mount.split(",").map((pair) => [pair.slice(0, pair.indexOf("=")), pair.slice(pair.indexOf("=") + 1)])));
  const volumes = nested(parsedMounts);
  const projection = JSON.parse(readFileSync(join(import.meta.dir, "../../🧬️schema/🔣️.json"), "utf8")).$defs.SourceDependencyProjection.const;
  assert.equal(fixture.sourceEndpointBasename, projection.sourceEndpointBasename);
  for (const mount of parsedMounts) assert.notEqual(posix.basename(mount.target!), fixture.sourceEndpointBasename, "Source dependency projection endpoints must remain replaceable on their parent filesystem, not be volume mountpoints");
  for (const mount of nestedMounts(parsedMounts)) assert.ok(mount.source!.includes("${devcontainerId}"), `The volume at ${mount.target} is nested in the checkout, so it must be private to it (\${devcontainerId})`);
  assert.deepEqual(volumes, nested(require("lodash").map(config.mounts, (mount: string) => require("lodash").fromPairs(require("lodash").map(mount.split(","), (pair: string) => require("lodash").split(pair, /=(.*)/s, 2))))));
  assert.deepEqual(volumes, fixture.workspaceVolumeTargets);
  const lodash = require("lodash"), policy = JSON.parse(readFileSync(join(workspace, fixture.storage.policy), "utf8")) as { maximumBytes: number; partitions: Record<string, { directory: string; capacityBytes: number }> };
  const partitions = Object.values(policy.partitions), volumeRoots = volumes.map((volume) => volume.slice(config.workspaceFolder.length + 1));
  for (const partition of partitions) {
    assert.ok(volumeRoots.some((root) => partition.directory.startsWith(`${root}/`)), `The native cache partition ${partition.directory} must live in a named volume, not the bind-mounted checkout`);
    assert.ok(volumeRoots.some((root) => { const relative = posix.relative(root, partition.directory); return relative !== "" && !relative.startsWith("..") && !isAbsolute(relative); }), `The native cache partition ${partition.directory} must live in a named volume (path oracle)`);
  }
  const capacity = partitions.reduce((total, partition) => total + partition.capacityBytes, 0);
  assert.equal(capacity, lodash.sumBy(partitions, "capacityBytes"));
  assert.ok(capacity <= policy.maximumBytes, "The partition capacities fit the repository cache budget");
  const declaredGigabytes = Number(/^(\d+)gb$/.exec(config.hostRequirements.storage)?.[1]), requiredGigabytes = Math.ceil((policy.maximumBytes / 1e9 + fixture.storage.workingSetGigabytes) * (100 + fixture.storage.headroomPercent) / 100);
  assert.ok(declaredGigabytes >= requiredGigabytes, `hostRequirements.storage ${config.hostRequirements.storage} must cover the ${policy.maximumBytes} byte cache budget, the ${fixture.storage.workingSetGigabytes} GB working set and ${fixture.storage.headroomPercent} % headroom (${requiredGigabytes} GB)`);
  assert.equal(config.containerEnv.LANG, fixture.locale);
  assert.equal(config.containerEnv.LC_ALL, fixture.locale);
  assert.ok(dockerfile.includes(`locale-gen ${fixture.locale}`) && dockerfile.includes(`ENV LANG=${fixture.locale}`), "The image generates the locale its environment declares");
  assert.deepEqual(config.onCreateCommand, ["sudo", "-n", "chown", `${config.remoteUser}:${config.remoteUser}`, ...volumes], "Docker creates a named volume nested in the checkout owned by root; the remote user must own it before postCreateCommand installs into it");
  for (const path of fixture.retiredScripts) assert.equal(existsSync(join(workspace, path)), false, `Retired lifecycle bypass: ${path}`);
  const rootTargets = JSON.parse(readFileSync(join(workspace, "📋️project.json"), "utf8")).targets;
  const target = rootTargets[fixture.setupTarget];
  assert.equal(target.cache, false); assert.deepEqual(target.outputs, []);
  assert.ok(target.options.command === "repo setup");
  assert.deepEqual(target.dependsOn, fixture.postCreateDependsOn, "Container creation must reach every zero-touch prerequisite: language environments, generated sources, agent instruction aliases and both MCP binaries");
  for (const dependency of fixture.postCreateDependsOn) if (!dependency.includes(":")) assert.ok(rootTargets[dependency], `Zero-touch prerequisite ${dependency} is not a root target`);
  assert.ok(rootTargets["deps-wasm"].dependsOn.includes("deps-trunk"), "Both rust-toolchain.toml wasm targets must be installed by one prerequisite chain");
  assert.equal(config.features["ghcr.io/devcontainers/features/rust:1"]?.version, "none", "rust-toolchain.toml is the only toolchain pin");
  assert.ok(!Object.keys(config.features).some((key) => /\/nx:/.test(key)), "Nx must come from the repository's locked bootstrap");
  assert.deepEqual(config.features[fixture.dockerDaemonFeature.id], fixture.dockerDaemonFeature.options, "Hub backends publish on 127.0.0.1, so the devcontainer needs its own Docker daemon (docker-in-docker, Docker CE on Ubuntu noble), not the host's socket");
  const readManifest = (path: string): ProjectManifest => JSON.parse(readFileSync(join(workspace, path), "utf8"));
  const catalog = await containerPlaygroundDeclarationsV1(workspace,invocation);
  const declaredPort = (command: ForwardedCommand): number => {
    if (command.playground !== undefined) {
      const row = catalog.find((candidate) => candidate.variant === command.playground);
      assert.ok(row, `Forwarded playground ${command.playground} is absent from the generated playground catalog`);
      const port = command.slot === 0 ? row.ports[command.surface!] : row.userPorts?.[command.surface!]?.[command.slot! - 1];
      assert.equal(port, command.slot === 0 ? lodash.get(row, ["ports", command.surface!]) : lodash.get(row, ["userPorts", command.surface!, command.slot! - 1]));
      assert.ok(port, `${command.label} names no catalog port`);
      return port;
    }
    const manifest = readManifest(command.manifest!);
    const tools = manifest.metadata?.semio?.dashboard?.tools;
    const tool = tools?.find((tool) => tool.id === command.tool);
    if (command.command !== undefined) {
      assert.deepEqual(lodash.get(lodash.find(tools, {id: command.tool}), "command"), command.command);
      assert.deepEqual(tool?.command, command.command);
    }
    const ready = command.tool !== undefined ? tool?.ready : manifest.targets?.[command.target!]?.metadata?.semio?.dashboard?.ready;
    const oracle = command.tool !== undefined ? lodash.get(lodash.find(lodash.get(manifest, ["metadata", "semio", "dashboard", "tools"]), { id: command.tool }), ["ready", "port"]) : lodash.get(manifest, ["targets", command.target!, "metadata", "semio", "dashboard", "ready", "port"]);
    assert.ok(ready?.port, `${command.label} declares no ready port in metadata.semio.dashboard of ${command.manifest}`);
    assert.equal(ready.port, oracle);
    return ready.port;
  };
  const served = (fixture.forwardedCommands as ForwardedCommand[]).map((command) => ({ label: command.label, port: declaredPort(command) }));
  const forwarded = [...served, ...fixture.forwardedUndeclaredPorts as { label: string; port: number }[]];
  assert.equal(new Set(forwarded.map((entry) => entry.port)).size, forwarded.length, "Every forwarded dashboard command owns a distinct port");
  const expectedPorts = forwarded.map((entry) => entry.port).sort((left, right) => left - right);
  assert.deepEqual([...config.forwardPorts].sort((left, right) => left - right), expectedPorts, "The devcontainer forwards exactly the ports the declared dashboard commands start (ready ports of metadata.semio.dashboard and playground catalog ports)");
  assert.deepEqual(Object.keys(config.portsAttributes).map(Number).sort((left, right) => left - right), expectedPorts, "Every forwarded port carries a label");
  for (const entry of forwarded) assert.equal(config.portsAttributes[String(entry.port)]?.label, entry.label, `Port ${entry.port} is labelled after its dashboard command`);
  assert.equal(JSON.parse(readFileSync(join(workspace, "package.json"), "utf8")).packageManager, `bun@${fixture.bun}`);
  assert.ok(dockerfile.includes(`ARG NODE_VERSION=${fixture.node}\n`));
  const runtime = dockerfile.match(/^RUN set -eu; \\\n[\s\S]*?(?=\n\n)/m)?.[0];
  assert.ok(runtime, "Runtime acquisition must be one checked image layer");
  const selector = runtime.replaceAll("\\\n", "\n").match(/case "\$runtime_arch" in[\s\S]*?esac;/)?.[0];
  assert.ok(selector, "Image must reject unsupported runtime architectures");
  const rows = [...selector.matchAll(/^\s*(amd64|arm64)\) node_archive="([^"]+)"; node_sha="([a-f0-9]{64})";;/gm)].map(([, architecture, nodeArchive, nodeSha256]) => ({ architecture, nodeArchive, nodeSha256 }));
  assert.deepEqual(require("lodash/sortBy")(rows, "architecture"), require("lodash/sortBy")(fixture.platforms, "architecture"));
  for (const tool of ["node"]) {
    assert.ok(runtime.indexOf(`"$${tool}_sha`) < runtime.indexOf("tar -xJf"), `${tool} verification must precede extraction`);
    assert.ok(runtime.includes(`test "$(${tool} --version)" = "${tool === "node" ? "v" : ""}$${tool.toUpperCase()}_VERSION"`));
  }
  assert.equal((runtime.match(/sha256sum -c -/g) ?? []).length, 1);
  assert.equal((runtime.match(/--max-time 300/g) ?? []).length, 1);
  assert.ok(!runtime.includes("oven-sh/bun"), "The image installs no Bun: the repo launcher provisions the pinned runtime");
  assert.ok(runtime.includes("https://nodejs.org/dist/v$NODE_VERSION/"));
  assert.ok(!/bun install|npm|curl[^\n]*\|\s*(?:ba)?sh/.test(runtime));
  assert.ok(!/(?:curl|wget)[^\n]*\|[^\n]*\bsh\b/.test(dockerfile), "The image pipes no unpinned installer into a shell; tools come from pinned features or checksum-verified archives");
  assert.equal(config.features[fixture.uvFeature.id]?.version, fixture.uvFeature.version, "uv comes from its pinned feature only");
  if (process.platform !== "win32") {
    const command = `${selector}\nprintf '%s|%s' "$node_archive" "$node_sha"`;
    for (const row of fixture.platforms) {
      const result = spawnSync("sh", ["-ec", command], { env: { ...process.env, runtime_arch: row.architecture }, encoding: "utf8", timeout: 5000 });
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.stdout, [row.nodeArchive, row.nodeSha256].join("|"));
    }
    for (const architecture of fixture.rejectedArchitectures) assert.notEqual(spawnSync("sh", ["-ec", command], { env: { ...process.env, runtime_arch: architecture }, encoding: "utf8", timeout: 5000 }).status, 0);
  }
}
