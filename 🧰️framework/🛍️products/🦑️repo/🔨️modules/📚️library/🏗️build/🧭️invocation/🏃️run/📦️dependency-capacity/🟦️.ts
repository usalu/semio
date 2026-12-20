import { lstatSync, realpathSync } from "node:fs";
import { dirname, join } from "node:path";
import { repositoryCachePartitionRootDataV1 } from "../../../../⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🟦️.ts";
import { readDependencyCapacityV1, type DependencyCapacityObservationV1 } from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/📦️dependency-capacity/🟦️.ts";
import { nativePartitionOfV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { NATIVE_DIRECTORY_SHARED_READ_POLICY_V1, withNativeDirectorySharedReadV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🤲️shared-read/🟦️.ts";
import { CATALOG_LANGUAGES_V1, defineCatalogV1, textV1 } from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import { resolveLanguageV1 } from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import schema from "./🔣️.json" with { type: "json" };

const policy = schema.$defs.Policy.const;
const texts = defineCatalogV1(schema.$defs.Texts.const);

async function sampleV1(root: string, signal?: AbortSignal): Promise<DependencyCapacityObservationV1 | undefined> {
  const leaseRoot = repositoryCachePartitionRootDataV1(root, "leases");
  const leaseDirectory = join(leaseRoot, "data");
  const lease = nativePartitionOfV1(leaseRoot);
  if (!lease?.attached || lease.root !== leaseRoot) return;
  const namespace = lstatSync(leaseDirectory, { bigint: true });
  if (!namespace.isDirectory() || realpathSync(leaseDirectory) !== leaseDirectory) return;
  const sameNamespace = () => {
    const current = lstatSync(leaseDirectory, { bigint: true, throwIfNoEntry: false });
    return current?.isDirectory() && current.dev === namespace.dev && current.ino === namespace.ino &&
      realpathSync(leaseDirectory) === leaseDirectory;
  };
  const dependencyRoot = repositoryCachePartitionRootDataV1(root, "dependencies");
  const timeoutMs = NATIVE_DIRECTORY_SHARED_READ_POLICY_V1.sampleWaitMilliseconds;
  const deadline = AbortSignal.timeout(timeoutMs * 2);
  const probe = signal ? AbortSignal.any([signal, deadline]) : deadline;
  const observed = await withNativeDirectorySharedReadV1({
    imageDirectory: dirname(dependencyRoot), leaseDirectory, signal: probe, timeoutMs,
  }, async () => {
    if (!sameNamespace()) return;
    const sampled = await readDependencyCapacityV1(dependencyRoot, probe);
    return sameNamespace() ? sampled : undefined;
  });
  return probe.aborted ? undefined : observed;
}

type ProbePorts = Readonly<{ sample: typeof sampleV1; now: () => number }>;

/** 📋️ Reports a recent dependency-store overage for the exact release plan as an advisory. */
export async function releaseDependencyAdvisoryV1(
  root: string, args: readonly string[], environment: NodeJS.ProcessEnv,
  signal?: AbortSignal, ports: ProbePorts = { sample: sampleV1, now: Date.now },
): Promise<string | undefined> {
  signal?.throwIfAborted();

  let observed: DependencyCapacityObservationV1 | undefined;
  try {
    observed = await ports.sample(root, signal);
  } catch {
    signal?.throwIfAborted();
    return;
  }
  signal?.throwIfAborted();
  if (!observed || !Number.isSafeInteger(observed.atMs) || !Number.isSafeInteger(observed.bytes) ||
      !Number.isSafeInteger(observed.maximumPhysicalBytes) || observed.maximumPhysicalBytes <= 0 ||
      observed.bytes <= observed.maximumPhysicalBytes) return;
  const elapsed = ports.now() - observed.atMs;
  if (elapsed < 0 || elapsed > policy.maximumMeasurementAgeMilliseconds) return;
  const language = resolveLanguageV1(CATALOG_LANGUAGES_V1, args, environment).language;
  return textV1(texts, "capacity-observed", language, {
    used: observed.bytes, capacity: observed.maximumPhysicalBytes, seconds: Math.floor(elapsed / 1000),
  });
}
