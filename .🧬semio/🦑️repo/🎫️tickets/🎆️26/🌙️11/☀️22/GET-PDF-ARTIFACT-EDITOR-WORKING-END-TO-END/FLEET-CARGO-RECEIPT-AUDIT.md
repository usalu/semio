# Fleet Cargo artifact and exact release receipt audit

Observed 2026-12-27 UTC, by reading current source. The active fleet run is owned by another worker; this audit did not submit or observe its terminal result.

## Conclusion

The declared fleet Cargo build is useful as a diagnostic and artifact transport, but its present result cannot satisfy the exact current PDF release assembly. No existing option on that operation requests or returns the native Cargo capture and provenance receipt, nor does it request the final-only rustc options used by the current candidate. A successful artifact transfer is not by itself a source-cut/compiler receipt.

## Exact result and custody

The declared result has version, kind, worker origin, operation, status, exitCode, seconds and bounded stdout/stderr tail; optional result, artifacts, fault, cause, capture, adoption, nativeSource and nativeSignature are defined in the remote-operation policy. Cargo output artifacts consist of path, sha256 and bytes. The worker finds only named packages' .wasm compiler artifacts and uploads those through the content store; the requester validates size and SHA-256 during retrieval. Source: remote-operation/📐️policy/🟦️.ts:36–52, 👷️worker/🟦️.ts:129–162 and 📦️artifacts/🟦️.ts:25–114.

The capture field is bounded-stream capture accounting (stdoutBytes, stderrBytes and dropped byte counts), included for failures when stream capture exists. It is not the semio.cargo.capture/v1 document. Optional nativeSource evidence has a source digest and file count, platform and architecture, and terminal token, snapshot/result digests and optional receipt-set digest/count. Its nativeSignature signs the origin, operation and that evidence. These fields are not generally emitted for Cargo: both client and worker require nativeSource to name a single JSON test-file on the matching native platform and architecture, and reject it for cargo build. Sources: remote-operation/🔌️client/🟦️.ts:103–105, 👷️worker/🟦️.ts:49–51, 139–146 and 🧾️native-source/🔏️signature/🟦️.ts:5. A receipt-set digest is not the actual Cargo receipt. This identifies the special evidence signature; it does not assert that the ordinary Cargo result lacks separate transport authentication.

The requester obtains a replicated checkout cut before placement. Worker readiness, pinned manifests/lock and declared closure check the operation's source context; they do not supply the exact native Cargo capture required by release. The fleet output parameter is requester-only and is not passed to the remote command. Sources: client/🟦️.ts:113–119, 👷️worker/🟦️.ts:47–58, 🧪️tests/build.test.ts:28–47.

## Exact release gate

The current ticket assembler calls stage-component.ts with --exact. It checks a successful semio.cargo.capture/v1, SHA-256 of the referenced receipt, unit compiler profiles and the exact final-only LTO command/receipt arguments. The stage also checks the provenance receipt; source-bound descriptor and staging checks must still pass. Sources: assemble-current-release.cjs:15–45, stage-component.ts:20–27 and final-only-component-profile.cjs.

The current candidate uses the standard repo Cargo ingress with --capture, Cargo rustc, snapshot-2 and final component CGU32 overrides, and final-only -C lto=off. Source: build-current-slim.cjs:13–23. The fleet catalogue exposes only configuration, target, packages, requester output and workspace for cargo build; it rejects undeclared arguments and launches repo cargo build, not the exact cargo rustc invocation. Source: remote-operation/🧪️tests/build.test.ts:20–32, 42–47. Thus transferring only its wasm, fabricating a capture, substituting stream accounting or weakening the assembler is not an admissible route.

## Supported next design boundary

A future schema-first declared operation could carry the exact approved compiler options and return a bounded, authenticated source-cut-bound capture, original native receipt and Wasm artifact, with their digests linked and verified by the existing release gate. It must preserve capacity admission, worker identity, actual graph/profile/command attestation, and source custody across platforms, including relocation-safe receipt handling. Such an operation and assembly integration are not established by the current API. The existing native test-file evidence path is not a Cargo alternative. No claim is made about the in-flight worker result or its eligibility until that job reports its own outcome.
