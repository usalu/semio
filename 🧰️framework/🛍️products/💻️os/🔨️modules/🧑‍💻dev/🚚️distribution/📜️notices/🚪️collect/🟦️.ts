import { resolve, dirname } from "node:path";
import { createIssuedResourceControlV1, scriptInvocationEnvironment, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { withRepositoryCompilerStoreV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts";
import { withRepositoryCargoRegistryReadyV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟢️ready/💾️storage/🟦️.ts";
import { readNativeCallerAuthorityV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import { preflightClosureV1, preflightPortsV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🚦️preflight/🟦️.ts";
import { preparedRendererRowsV1 } from "../../../🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📋️contract/🟦️.ts";
import { releaseNoticesV1, type NoticesV1 } from "../🟦️.ts";

/** 🚪️ The notices of one site of this checkout: its components, its engines and the pages of its variant. */
export async function collectReleaseNoticesV1(workspace: string, output: string, variant: string, declared: readonly string[], cargoHome?: string): Promise<NoticesV1> {
  const request = { variant, renderer: "react", profile: "release" as const };
  const components = [...declared, ...preparedRendererRowsV1(variant).map(row => row.manifest)];
  const pages = (await preflightPortsV1.pages(workspace, request)).map(row => row.entry);
  return releaseNoticesV1(workspace, output, preflightClosureV1, components, pages, cargoHome);
}

const REGISTRY_PORTS_V1 = { control: createIssuedResourceControlV1, environment: scriptInvocationEnvironment, store: withRepositoryCompilerStoreV1, registry: withRepositoryCargoRegistryReadyV1, authority: readNativeCallerAuthorityV1 };

/** 🔒️ Holds the admitted Cargo registry while the release reads its licence sources. */
export async function withReleaseNoticeRegistryV1<T>(workspace: string, invocation: ScriptInvocation, manifests: readonly string[], collect: (home: string) => Promise<T>, ports: Partial<typeof REGISTRY_PORTS_V1> = {}): Promise<T> {
  const owner = { ...REGISTRY_PORTS_V1, ...ports }, root = resolve(workspace), control = owner.control(invocation, "release:notices", 0), environment = owner.environment(invocation, process.env);
  const authority = owner.authority(invocation.capabilities);
  const requests = [...new Set(manifests)].map(manifest => { const path = resolve(root, manifest); return { manifest: path, cwd: dirname(path), args: ["fetch", "--locked", "--manifest-path", path, ...(authority.network.offline ? ["--offline"] : [])] }; });
  if (!requests.length || requests.length > 64) throw new Error("Bounded release Cargo manifest selection required");
  return owner.store(root, "release", control, environment, async (store, actual) => {
    const home = store.environment.CARGO_HOME; if (!home) throw new Error("Admitted Cargo home required");
    await store.storage.recheck();
    const first = requests[0]!;
    const options = { invocation, consumption: { kind: "resolution" as const }, workspace: root, cwd: first.cwd, manifest: first.manifest, args: first.args, network: authority.network, control: actual, storage: store.storage, environment: store.environment, home, requests };
    const missing = async (): Promise<void> => { throw new Error("Release Cargo registry readiness is unavailable"); };
    const result = await owner.registry(options, missing, missing, () => collect(home));
    await store.storage.recheck();
    return result;
  });
}

/** 📚️ Collects one site under the admitted compiler and Cargo registry reader. */
export async function collectHeldReleaseNoticesV1(workspace: string, output: string, variant: string, declared: readonly string[], invocation: ScriptInvocation): Promise<NoticesV1> {
  const components = [...declared, ...preparedRendererRowsV1(variant).map(row => row.manifest)];
  return withReleaseNoticeRegistryV1(workspace, invocation, components, home => collectReleaseNoticesV1(workspace, output, variant, declared, home));
}
