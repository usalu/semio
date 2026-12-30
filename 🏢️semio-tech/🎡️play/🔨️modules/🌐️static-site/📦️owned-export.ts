import type {ScriptInvocation} from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {scriptCompilerAdmissionControlV1} from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import {withViteArtifactV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🎮️playground/🟦️.ts";

/** 🔒️ Holds the published release bundle while its consumer exports it. */
export function withOwnedSiteBundleV1<T>(repository: string, variant: string, invocation: ScriptInvocation, publish: (path: string) => Promise<T>): Promise<T> {
  const owner = `os-dev:local-bundle:${variant}:react`;
  return publishHeldBundleV1(consume => withViteArtifactV1(repository, "release", owner, invocation, scriptCompilerAdmissionControlV1(invocation, "play:site-export", 0), artifact => consume(artifact.path)), publish);
}

/** 🧷️ Keeps publication within the owner's held bundle callback. */
export function publishHeldBundleV1<T>(hold: (consume: (path: string) => Promise<T>) => Promise<T>, publish: (path: string) => Promise<T>): Promise<T> {
  return hold(publish);
}

export const ENERGY_BUNDLE_TARGET = "@semio-tech/framework-os-dev:build-local-bundle-energy-react-release";

/** 📦️ Publishes only after the declared bundle producer has succeeded. */
export async function buildAndExportEnergyV1<T>(run: (target: string) => Promise<void>, publish: () => Promise<T>): Promise<T> {
  await run(ENERGY_BUNDLE_TARGET);
  return publish();
}
