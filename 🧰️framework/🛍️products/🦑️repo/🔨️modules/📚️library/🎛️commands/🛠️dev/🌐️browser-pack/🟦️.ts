import { rawBrowserExportOwnerV1 } from "./🧬️raw/🟦️.ts";
import { exportRawViteArtifactV1 } from "./📤️raw/🟦️.ts";
import { withViteArtifactV1 } from "../../../⚡️caching/🌐️vite/💾️storage/🟦️.ts";
import { isAbsolute, relative, resolve, sep } from "node:path";
import { createIssuedResourceControlV1, withIssuedResourceOperationV1, type ScriptInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { prepareReleaseV1, releaseSiteV1, withReleaseHeldLicencesV1 } from "../../../../../../💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🏷️release/🟦️.ts";
import { verifyDrawNativeSourcesV1 } from "./🧾️native-source/🟦️.ts";
import { verifyDrawViteSourcesV2, verifyDrawViteStartupV2 } from "./🧾️vite-source/🟦️.ts";
import { drawStartRosterV1 } from "./🚀️draw-start/🟦️.ts";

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
  const rawOwner = args.length === 4 && args[3] === "--raw" ? rawBrowserExportOwnerV1(args[0]!) : undefined;
  if (!(args.length === 3 || rawOwner) || !/^[a-z0-9]+(?:-[a-z0-9]+)*$/u.test(args[0]!) || JSON.stringify(original) !== JSON.stringify(["repo", "dev", "browser-pack", ...args])) throw new Error("Exact browser pack invocation required");
  const root = resolve(workspace), [variant, source, output] = [args[0]!, resolve(root, args[1]!), resolve(root, args[2]!)];
  const inside = (path: string) => { const name = relative(root, path); return name !== "" && name !== ".." && !name.startsWith(".." + sep) && !isAbsolute(name); };
  const apart = (parent: string, child: string) => { const name = relative(parent, child); return name !== "" && name !== ".." && !name.startsWith(".." + sep) && !isAbsolute(name); };
  if (!inside(source) || !inside(output) || source === output || apart(source, output) || apart(output, source)) throw new Error("Separate workspace distribution and candidate required");
  if (rawOwner) {
    const control = createIssuedResourceControlV1(invocation, "release:vite-input", 0);
    const receipt = await exportRawViteArtifactV1(root, source, output, variant, body => withViteArtifactV1(root, "release", rawOwner, invocation, control, body), control.signal);
    console.log(`[release] raw export ${receipt.files.length} files`);
    return;
  }
  const kind = process.env.SEMIO_RELEASE_KIND ?? "preview";
  if (kind !== "preview" && kind !== "release") throw new Error("Invalid release kind");
  if (kind === "release" && variant === "stdio-ifc-4x3") throw new Error("IFC direct release requires native component custody");
  const site = releaseSiteV1(variant);
  const control = createIssuedResourceControlV1(invocation, "release:vite-input", 0);
  const candidate = await withReleaseHeldLicencesV1(root, variant, invocation, licences =>
    withViteArtifactV1(root, "release", `os-dev:${variant}:react`, invocation, control, artifact =>
      stageHeldViteInputV1(artifact, source, async heldSource => {
        const productionDraw = variant === "draw" && kind === "release";
        const witnessedVariant = kind === "release" && (variant === "draw" || variant === "stdio-gltf") ? variant : undefined;
        const verifySources = witnessedVariant ? async () => {
          artifact.control.signal.throwIfAborted();
          console.log(`[release] checking ${witnessedVariant} frontend sources`);
          const frontend = await verifyDrawViteSourcesV2(root, heldSource, artifact.control.signal, witnessedVariant);
          if (productionDraw) await verifyDrawNativeSourcesV1(root, heldSource, artifact.control.signal, (done, total) => {
            if (done === total || done % 2048 === 0) console.log(`[release] Draw native sources ${done}/${total}`);
          });
          return frontend;
        } : undefined;
        const frontend = await verifySources?.();
        const startup = productionDraw ? await drawStartRosterV1(heldSource, artifact.control.signal) : undefined;
        const prepared = await prepareReleaseV1({
          source: heldSource, output, workspace: root, site, kind, licences, signal: artifact.control.signal,
          ...(frontend && { start: [...(startup?.start ?? []), ...frontend.startup.map(row => row.path)], ...(startup && { coreContent: startup.coreContent }) }),
          progress: ({ done, total, path }) => console.log(`[release] ${done + 1}/${total} ${path}`),
        });
        startup?.verify(prepared.release);
        if (verifySources && frontend) verifyDrawViteStartupV2(prepared.release, frontend, await verifySources());
        return prepared;
      })));
  await withIssuedResourceOperationV1(control, () => candidate.publishReceipt(control.signal));
  console.log(`[release] ${candidate.release.files.length} files, version ${candidate.release.version.slice(0, 16)}`);
}
