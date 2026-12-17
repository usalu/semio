import { lstat, mkdir, open, readFile, realpath } from "node:fs/promises";
import { isAbsolute, join, relative, sep } from "node:path";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { requireIssuedResourceControlInvocationV1 } from "@semio-tech/process/routing";
import { recheckRetainedPlaygroundPreparationOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts";
import { runNativeCargoWordsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧪️testing/🦀️cargo/🛤️native/🟦️.ts";
import { pdfTicketOutputV1 } from "./connected-output.ts";
import { pdfNativeCargoPrefixV1, pdfNativeCargoRequestsV1 } from "./native-cargo-requests.ts";
import { assertNativeTrirootV1 } from "./native-triroot.mjs";
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import captureSchema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/📸️capture/🧬️schema/capture.json" with { type: "json" };
import { nativeCargoCaptureMatchesV1 } from "./native-cargo-capture.mjs";

/** 🛂 Runs one declared gate only while its retained source overlay and issued control are held. */
export async function runPdfNativeCargoOwnerV1(invocation: Parameters<typeof recheckRetainedPlaygroundPreparationOverlayV1>[0], cut: Parameters<typeof recheckRetainedPlaygroundPreparationOverlayV1>[1], overlay: Parameters<typeof recheckRetainedPlaygroundPreparationOverlayV1>[2], control: Parameters<typeof recheckRetainedPlaygroundPreparationOverlayV1>[3], digest: string, sourceRoot: string, gate: 0 | 1, evidence: string): Promise<void> {
  requireIssuedResourceControlInvocationV1(control, invocation);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities), facts = await recheckRetainedPlaygroundPreparationOverlayV1(invocation, cut, overlay, control);
  const logical = pdfNativeCargoRequestsV1[gate], launches = "launches" in authority.original ? authority.original.launches : undefined;
  if (!logical || !launches?.some(words => JSON.stringify(words) === JSON.stringify(["repo", ...logical])) || facts.sourceDigest !== digest || authority.original.buildMode !== "prototype") throw new Error("Exact issued PDF Cargo request and retained digest required");
  const { workspace, codeRoot: code, sourceRoot: source } = await assertNativeTrirootV1(authority, facts, { workspace: authority.originalRoot, codeRoot: authority.codeRoot, sourceRoot, sourceDigest: digest }), root = await realpath(facts.overlayRoot);
  if (workspace !== authority.repositoryRoot || workspace !== authority.originalRoot || code !== authority.codeRoot || source !== facts.sourceRoot || source !== sourceRoot || root !== facts.overlayRoot) throw new Error("Physical retained PDF Cargo owners required");
  const output = await pdfTicketOutputV1(invocation, import.meta.dir), directory = await realpath(evidence), part = relative(output, directory);
  if (!part || part === ".." || part.startsWith(`..${sep}`) || isAbsolute(part) || directory !== evidence) throw new Error("Physical original ticket evidence directory required");
  const manifest = await realpath(join(root, logical[pdfNativeCargoPrefixV1.length]!)), manifestPart = relative(root, manifest);
  if (manifest !== join(root, logical[pdfNativeCargoPrefixV1.length]!) || !manifestPart || manifestPart === ".." || manifestPart.startsWith(`..${sep}`) || isAbsolute(manifestPart)) throw new Error("Physical manifest must be inside retained overlay");
  const anchor = join(directory, "anchor-pdfs");
  await mkdir(anchor, { recursive: true });
  if (await realpath(anchor) !== anchor) throw new Error("Physical anchor directory required");
  const name = gate === 0 ? "cargo-pdf-native" : "cargo-stdio-contract-editing-details", stdout = await open(join(directory, `${name}.log`), "wx");
  try {
    const stderr = await open(join(directory, `${name}.log.err`), "wx");
    try {
      await recheckRetainedPlaygroundPreparationOverlayV1(invocation, cut, overlay, control);
      const words = [...logical]; words[pdfNativeCargoPrefixV1.length] = manifest;
      const capture = join(directory, `${name}.capture.json`);
      try { await lstat(capture); throw new Error("Native Cargo capture already exists"); }
      catch (caught) { if ((caught as NodeJS.ErrnoException).code !== "ENOENT") throw caught; }
      words.splice(1, 0, "--source-root", root, "--capture", capture);
      const remaining = control.remainingMilliseconds();
      if (remaining !== null && remaining <= 0) throw new Error("PDF Cargo deadline exhausted");
      await runNativeCargoWordsV1(name, words, root, { SEMIO_WORKSPACE_ROOT: workspace, REPO_ROOT: workspace, SEMIO_BUILD_MODE: "prototype", SEMIO_SOURCE_SNAPSHOT_RECEIPT: undefined, SEMIO_LAND_OVERLAY_ROOT: root, SEMIO_LANGUAGE: "en", SEMIO_PDF_CLIPBOARD_ANCHOR_DIR: anchor, RUST_MIN_STACK: String(64 << 20), RUST_TEST_THREADS: "1" }, { signal: control.signal, maximumMilliseconds: remaining ?? undefined, files: { stdout: stdout.fd, stderr: stderr.fd } });
      const before = await lstat(capture, { bigint: true });
      if (!before.isFile() || before.isSymbolicLink() || before.nlink !== 1n || before.size > 16777216n || await realpath(capture) !== capture) throw new Error("Physical bounded native Cargo capture required");
      const bytes = await readFile(capture), after = await lstat(capture, { bigint: true }), result = JSON.parse(bytes.toString("utf8"));
      if (before.dev !== after.dev || before.ino !== after.ino || before.size !== after.size || before.mtimeNs !== after.mtimeNs || before.ctimeNs !== after.ctimeNs || validateJsonSchemaSubset(captureSchema.definitions.Result, result, captureSchema).length || !nativeCargoCaptureMatchesV1(result, root)) throw new Error("Native Cargo capture did not prove the held overlay");
      await recheckRetainedPlaygroundPreparationOverlayV1(invocation, cut, overlay, control);
    } finally { await stderr.close(); }
  } finally { await stdout.close(); }
}
