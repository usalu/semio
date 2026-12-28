import { withViteArtifactV1 } from "../../../⚡️caching/🌐️vite/💾️storage/🟦️.ts";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { createIssuedResourceControlV1, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { releaseSiteV1, stageReleaseV1, withReleaseHeldLicencesV1 } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts";

/** 📌️ Keeps staging inside the admitted Vite artifact consumer. */
export async function stageHeldViteInputV1<T>(artifact: { path: string; recheck(): Promise<void> }, source: string, stage: (path: string) => Promise<T>): Promise<T> {
  if (resolve(source) !== resolve(artifact.path)) throw new Error("Admitted Vite output required");
  await artifact.recheck();
  const result = await stage(artifact.path);
  await artifact.recheck();
  return result;
}

/** 📦️ Stages a local release only after its complete notices have been collected under registry custody. */
export async function runNativeBrowserPackV1(workspace: string, invocation: ScriptInvocation, args: readonly string[]): Promise<void> {
  const original = (invocation.capabilities as { arguments?: readonly string[] }).arguments;
  if (args.length !== 3 || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(args[0]!) || JSON.stringify(original) !== JSON.stringify(["repo", "dev", "browser-pack", ...args])) throw new Error("Exact browser pack invocation required");
  const root = resolve(workspace), [variant, source, output] = [args[0]!, resolve(root, args[1]!), resolve(root, args[2]!)];
  const inside = (path: string) => { const name = relative(root, path); return name !== "" && name !== ".." && !name.startsWith(".." + sep) && !isAbsolute(name); };
  const apart = (parent: string, child: string) => { const name = relative(parent, child); return name !== "" && name !== ".." && !name.startsWith(".." + sep) && !isAbsolute(name); };
  if (!inside(source) || !inside(output) || source === output || apart(source, output) || apart(output, source)) throw new Error("Separate workspace distribution and candidate required");
  const kind = process.env.SEMIO_RELEASE_KIND ?? "preview";
  if (kind !== "preview" && kind !== "release") throw new Error("Invalid release kind");
  const site = releaseSiteV1(variant);
  const result = await withReleaseHeldLicencesV1(root, variant, invocation, licences => withViteArtifactV1(root, "release", `os-dev:${variant}:react`, invocation, createIssuedResourceControlV1(invocation, "release:vite-input", 0), artifact => stageHeldViteInputV1(artifact, source, heldSource => stageReleaseV1({ source: heldSource, output, site, kind, licences, signal: artifact.control.signal, progress: ({ done, total, path }) => console.log(`[release] ${done + 1}/${total} ${path}`) }))));
  console.log(`[release] ${result.files.length} files, version ${result.version.slice(0, 16)}`);
}
