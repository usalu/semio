import assert from "node:assert/strict";
import { once } from "node:events";
import { isAbsolute, join } from "node:path";
import type { Readable } from "node:stream";
import { terminateOwnedChildTree } from "@semio-tech/process/execution";
import { publishedCatalogProjectionRootV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { publishNativePlaygroundRuntimeV1, withNativeRuntimeV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⌨️native-entrypoint/📦️modules/🟦️.ts";
import { scriptCompilerAdmissionControlV1, type CompilerAdmissionControl } from "@semio-tech/process/compiler-capacity";
import { validateTrustedPluginModuleIndexV1 } from "@semio-tech/plugin-registry/deployment/schema";
import { type CargoExecutableTestRequestV1, withRepositoryCargoTestExecutableV1 } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧪️testing/📦️executable/🟦️.ts";
import { scriptResourceProcessEnvironmentV1 } from "@semio-tech/process/routing";
import type { ScriptInvocation } from "@semio-tech/process/routing";
import { deliverCredentialEnvelopeToChild } from "../../../🔐️auth/📤️credential-delivery/🟦️.ts";
import { issueLocalCredential } from "../../../🚀️local-bootstrap/🔐️credential-issuance/🟦️.ts";
import { TRUSTED_CATALOG_READINESS_STALL_BOUND_MS, type LocalHubHostV1, type LocalHubRun, finishLocalHub, startLocalHub, waitForReadiness, withBuiltLocalHubHostV1, withLocalHubHostTaskV1, withLocalHubRunTaskV1 } from "../../../🚀️local-bootstrap/🏃️execution/🟦️.ts";
import { mountedAuthoredOwnerIdsV1, selectMountedTrustedCatalogV1 } from "../📋️index/selection.ts";
import { withRetainedMaterializedTrustedCatalogBundleV1 } from "../../../🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🧱️materialized-bundle/🟦️.ts";
import { liveDirectoryCommandRequestId, postLiveDirectoryCommand } from "../../../🚀️local-bootstrap/🧰️mcp-process-support/🟦️.ts";
import nativeContract from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔬️wgpu-renderer-renderer-io-retained/🧪️native-hub-group.json" with { type: "json" };

const capturePrefix = "native-hub-group-evidence ";

export const nativeMountedRendererTestRequestV1 = {
  version: 1,
  manifest: "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️packages/🦀️rust/Cargo.toml",
  package: "semio-renderer-wgpu",
  target: { kind: "lib", name: "semio_renderer_wgpu" },
  arguments: ["native_hub_group_hot_swap_retains_the_mounted_session", "--ignored", "--nocapture"],
} as const satisfies CargoExecutableTestRequestV1;

export function readProtectedNativeMountedCapture(stdout: string, scope: Readonly<{ host: string; space: string }>) {
  const captured = stdout.split(/\r?\n/u)
    .map(line => line.replace(/^test [\w:]+ \.\.\. /u, ""))
    .filter(line => line.startsWith(capturePrefix));
  assert.equal(captured.length, 1, "Expected one capture from the protected native child");
  const evidence = JSON.parse(captured[0]!.slice(capturePrefix.length));
  assert(evidence && typeof evidence === "object" && !Array.isArray(evidence), "Native mounted capture must be an object");
  assert.equal(evidence.host, scope.host, "Native mounted capture host");
  assert.equal(evidence.space, scope.space, "Native mounted capture workspace");
  const { host, session, offer, space } = evidence;
  assert(typeof session === "string" && session.length > 0);
  assert(typeof offer === "string" && offer.length > 0);
  assert(Array.isArray(evidence.groups) && evidence.groups.length === nativeContract.groups.length);
  const witness = nativeContract.groups.find(group => group.tag === nativeContract.retain.tag)!.members;
  const groups = nativeContract.groups.map(({ tag, members }, index) => {
    const group = evidence.groups[index];
    assert.equal(group.tag, tag);
    assert(Array.isArray(group.steps) && group.steps.length === nativeContract.actions.length);
    const retained = tag === nativeContract.retain.during ? witness : [];
    const steps = nativeContract.actions.map((expected, step) => {
      const row = group.steps[step];
      assert.equal(row.action, expected.action);
      assert.equal(row.terminal, expected.terminal);
      for (const field of ["host", "session", "offer"] as const) assert.equal(row[field], evidence[field]);
      const activeMembers = expected.mounted ? members : [];
      assert.deepEqual(row.members, activeMembers, "Exact mounted group members");
      assert.deepEqual(row.retained, retained, "Unrelated group must retain its members");
      if (expected.mounted) assert(typeof row.generation === "string" && row.generation.length > 0);
      else assert.equal(row.generation, null);
      return {
        action: expected.action, terminal: expected.terminal, generation: row.generation,
        members: activeMembers.slice(), retained: retained.slice(), host, session, offer,
      };
    });
    assert.notEqual(steps[0]!.generation, steps[1]!.generation);
    assert.equal(steps[1]!.generation, steps[2]!.generation);
    return { tag, steps };
  });
  return { host, session, offer, space, groups };
}

async function captureStdout(stream: Readable): Promise<string> {
  const chunks: Buffer[] = [];
  let length = 0;
  for await (const chunk of stream) {
    const bytes = Buffer.from(chunk);
    length += bytes.length;
    assert(length <= 128 * 1024, "Native mounted output exceeded 128 KiB");
    chunks.push(bytes);
  }
  return Buffer.concat(chunks).toString("utf8");
}

function createdWorkspace(response: { status: number; text: string }): string {
  assert.equal(response.status, 202, "Hub must admit the private workspace");
  const body = JSON.parse(response.text);
  const event = body.events?.find((row: { body?: { kind?: string } }) => row.body?.kind === "space.created");
  const space = event?.body?.spaceId;
  assert(typeof space === "string" && space.length > 0, "Hub workspace receipt has no space ID");
  return space;
}

/** 🪪 Launches the retained Rust group law with the normal, scoped native credential pipe. */
export async function proveProtectedNativeMountedGroup(
  run: LocalHubRun,
  profile: string,
  resources: Readonly<{ executable: string; arguments: readonly string[]; modulesRoot: string; catalogRoot: string }>,
  sequence: number,
) {
  assert(isAbsolute(resources.executable) && isAbsolute(resources.modulesRoot), "Prepared native artifacts require absolute paths");
  return withLocalHubRunTaskV1(run, async (control, context) => {
    const credential = await issueLocalCredential(run, profile, "native", sequence);
    try {
      const space = createdWorkspace(await postLiveDirectoryCommand(run, credential.capability, liveDirectoryCommandRequestId(), {
        kind: "create-space",
        name: "Native plugin groups",
        spaceKind: "studio",
        visibility: "private",
      }));
      const environment = scriptResourceProcessEnvironmentV1(control, {
        ...context.environment,
        S_DATA_DIR: join(run.runRoot, "native-group-data"),
        SEMIO_EXECUTION_TARGET_STORE_DIR: join(run.runRoot, "native-group-components"),
        SEMIO_NATIVE_GROUP_MODULES_ROOT: resources.modulesRoot,
        SEMIO_PLUGIN_CATALOG: resources.catalogRoot,
        SEMIO_RUNTIME_ASSETS: context.workspace,
        SEMIO_NATIVE_GROUP_SPACE_ID: space,
      });
      const signal = AbortSignal.any([control.signal, AbortSignal.timeout(1_200_000)]);
      signal.throwIfAborted();
      const child = await deliverCredentialEnvelopeToChild(resources.executable, resources.arguments, credential,
        "native", "http://127.0.0.1:" + run.port, environment, undefined, context.workspace);
      const stop = () => terminateOwnedChildTree(child);
      signal.addEventListener("abort", stop, { once: true });
      const terminal = child.exitCode !== null || child.signalCode !== null ? Promise.resolve() : once(child, "close");
      try {
        signal.throwIfAborted();
        assert(child.pid && child.stdout && child.stderr, "Native group child is missing its process or output");
        const [stdout] = await Promise.all([captureStdout(child.stdout), captureStdout(child.stderr), terminal]);
        signal.throwIfAborted();
        assert.equal(child.exitCode, 0, "Native group process failed (" + (child.signalCode ?? child.exitCode) + ")");
        return readProtectedNativeMountedCapture(stdout, { host: String(child.pid), space });
      } finally {
        signal.removeEventListener("abort", stop);
        if (child.exitCode === null && child.signalCode === null) stop();
        await terminal;
      }
    } finally {
      credential.capability = "";
    }
  });
}

/** 🧪️ Publishes the mounted group closure for the retained native shell law through a private Hub. */
export async function runNativeMountedCatalogCheck(invocation: ScriptInvocation, segments: readonly string[]): Promise<void> {
  if (segments.length === 1 && segments[0] === "--plan") {
    console.log(mountedAuthoredOwnerIdsV1().join(" "));
    return;
  }
  assert.equal(segments.length, 0, "The mounted native check selects its managed renderer test");
  const control = scriptCompilerAdmissionControlV1(invocation, "hub:native-mounted-group", 0);
  await withBuiltLocalHubHostV1(invocation, control, async (host, context) => {
    const selection = await selectMountedTrustedCatalogV1(host, context.control);
    const publication = await withRetainedMaterializedTrustedCatalogBundleV1(host, context.control, selection, async (_receipt, _phase, publish) => publish());
    await provePublishedNativeMountedCatalogV1(host, context.control, publication.generationId);
  }, { snapshotSources: true, isolatedBackend: "sqlite" });
}

/** 🔬 Runs the protected native shell law against the previously verified Hub generation. */
export function provePublishedNativeMountedCatalogV1(host: LocalHubHostV1, control: CompilerAdmissionControl, expectedGenerationId: string): Promise<void> {
  return withLocalHubHostTaskV1(host, control, async context => {
    const { invocation } = context;
    const catalogRoot = publishedCatalogProjectionRootV1(context.workspace, context.environment);
    assert(catalogRoot, "The generated native plugin catalog is required");
    await publishNativePlaygroundRuntimeV1(context.workspace, invocation, nativeContract.hostVariant, context.control.signal);
    const profile = { profileId: "native-mounted-group", subject: "native-mounted-group-author", displayName: "Native Marketplace", allowedClientClasses: ["native"] as const };
    const run = await startLocalHub(host, [profile], { capture: true });
    try {
      await waitForReadiness(run, false, TRUSTED_CATALOG_READINESS_STALL_BOUND_MS);
      const response = await fetch("http://127.0.0.1:" + run.port + "/trusted-catalog/plugin-modules", {
        signal: AbortSignal.any([context.control.signal, AbortSignal.timeout(5_000)]),
      });
      assert.equal(response.status, 200);
      assert.equal(response.headers.get("cache-control"), "no-store");
      const index = validateTrustedPluginModuleIndexV1(await response.json());
      assert.equal(index.generationId, expectedGenerationId, "Native Hub must serve the verified mounted catalog");
      await withNativeRuntimeV1(context.workspace, invocation, nativeContract.hostVariant, context.control, async (modulesRoot, manifest, runtimeControl) => {
        assert(manifest.modules.some(owner => owner.pluginId === nativeContract.hostPlugin), "No native Space boot module");
        const evidence = await withRepositoryCargoTestExecutableV1(
          nativeMountedRendererTestRequestV1, context.workspace, invocation, runtimeControl,
          ({ executable, request, control }) => withLocalHubHostTaskV1(host, control, () =>
            proveProtectedNativeMountedGroup(run, profile.profileId, { executable, arguments: request.arguments, modulesRoot, catalogRoot }, 2),
          ),
        );
        console.log(capturePrefix + JSON.stringify(evidence));
      });
    } finally {
      await finishLocalHub(run);
    }
  });
}
