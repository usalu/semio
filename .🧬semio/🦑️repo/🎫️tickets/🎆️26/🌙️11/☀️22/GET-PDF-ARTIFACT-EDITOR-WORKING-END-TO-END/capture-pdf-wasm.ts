import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { copyFile, mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { buildAdmittedCargoArtifactsV1, CARGO_ADMISSION_PROVIDER_V1 } from "@semio-tech/process/cargo-test";
import { scriptCompilerAdmissionControlV1 } from "@semio-tech/process/compiler-capacity";
import { withCapturedCargoArtifactsTaskV1 } from "@semio-tech/process/native-build";
import { decodeCargoProvenanceV1 } from "@semio-tech/process/native-receipt";
import { findWorkspaceRoot, receiveScriptProcessInvocation, requireIssuedResourceControlInvocationV1 } from "@semio-tech/process/routing";
import { loadScriptProviderV1 } from "@semio-tech/process/packages/typescript/providers";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { providerCaptureSelection, retainedPdfCustody, validatePdfCustody, validatePrerequisiteCustody } from "./pdf-custody.ts";

const root = findWorkspaceRoot(import.meta.dir);
const generated = join(import.meta.dir, "🗑️generated");

async function digest(path: string, signal: AbortSignal): Promise<string> {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(path, { signal })) hash.update(chunk);
  return hash.digest("hex");
}

await receiveScriptProcessInvocation(process.env, async invocation => {
  const selection = providerCaptureSelection(process.argv.slice(2));
  const packages = selection.packages;
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  if (resolve(authority.repositoryRoot) !== resolve(root) || authority.original.buildMode !== "prototype") throw Error("Original prototype repository authority required");
  const control = scriptCompilerAdmissionControlV1(invocation, "ticket:pdf-wasm-capture", 0);
  requireIssuedResourceControlInvocationV1(control, invocation);
  await loadScriptProviderV1(CARGO_ADMISSION_PROVIDER_V1);
  if (selection.checkAuthority) {
    process.stdout.write("Original prototype repository authority and Cargo provider accepted\n");
    return;
  }
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "pdf-wasm-capture-"));
  let complete = false;
  try {
    let receipt: { observationSha256: string; files: { name: string; sha256: string }[] } | undefined;
    await buildAdmittedCargoArtifactsV1(join(root, "🌎️hub", "Cargo.toml"), [...packages.flatMap(name => ["-p", name]), "--lib", "--target", "wasm32-wasip2", "--profile", "prototype"], root, {
      producer: "artifact", invocation, control, deliverables: [".wasm"],
      consume: capture => withCapturedCargoArtifactsTaskV1(capture, async view => {
        const observation = decodeCargoProvenanceV1(view.observation);
        if (observation.status !== 0 || observation.cancelled) throw Error("Successful compiler observation required");
        const files: { name: string; sha256: string }[] = [];
        for (const name of packages.map(name => `${name.replaceAll("-", "_")}.wasm`)) {
          const source = view.files.get(name);
          if (!source) throw Error(`Missing captured component ${name}`);
          const hashes = new Set(observation.units.flatMap(unit => unit.artifacts.filter(artifact => basename(artifact.path) === name && artifact.sha256).map(artifact => artifact.sha256!)));
          const sha256 = await digest(source, view.control.signal);
          if (!hashes.has(sha256)) throw Error(`Compiler observation does not match ${name}`);
          const destination = join(directory, name);
          await copyFile(source, destination);
          if (await digest(destination, view.control.signal) !== sha256) throw Error(`Copied component does not match ${name}`);
          files.push({ name, sha256 });
        }
        await view.recheck();
        receipt = { observationSha256: view.observationSha256, files };
      }),
    });
    if (!receipt) throw Error("Completed compiler capture required");
    const path = join(directory, "receipt.json");
    const completed = retainedPdfCustody(directory, receipt.observationSha256, receipt.files);
    if (selection.prerequisites) validatePrerequisiteCustody(completed);
    else validatePdfCustody(completed);
    await writeFile(path, JSON.stringify(completed, null, 2) + "\n", { flag: "wx" });
    complete = true;
    process.stdout.write(`${path}\n`);
  } finally {
    if (!complete) await rm(directory, { recursive: true, force: true });
  }
});
