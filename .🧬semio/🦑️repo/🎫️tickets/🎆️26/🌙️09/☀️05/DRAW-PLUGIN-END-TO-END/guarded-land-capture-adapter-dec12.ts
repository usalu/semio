import { lstatSync, readdirSync, realpathSync } from "node:fs";
import { join, resolve } from "node:path";
import { landChangesetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

/** 🧩 Captures the exact retained Land bytes and staged executable modes into a guarded checkout. */
export async function captureLandStageV1(request, directory, capture) {
  const stage = resolve(directory), tree = join(stage, "tree");
  const identity = lstatSync(stage, { bigint: true });
  if (!identity.isDirectory() || identity.isSymbolicLink()) throw Error("Invalid Land stage");
  const real = realpathSync(stage);
  const scan = () => {
    const walk = folder => {
      const directory = lstatSync(folder);
      if (!directory.isDirectory() || directory.isSymbolicLink()) throw Error("Invalid Land tree");
      for (const entry of readdirSync(folder, { withFileTypes: true })) {
        const path = join(folder, entry.name), stat = lstatSync(path);
        if (stat.isSymbolicLink()) throw Error("Invalid Land tree entry");
        if (stat.isDirectory()) walk(path);
        else if (!stat.isFile()) throw Error("Invalid Land tree entry");
      }
    };
    walk(tree);
    const changes = landChangesetV1(stage);
    if (!changes.entries.length) throw Error("Empty Land stage");
    return changes.entries.map(entry => {
      if (entry.op === "delete") return { path: entry.path, base: entry.base, change: { kind: "delete" } };
      const contents = changes.bytes.get(entry.path);
      if (!contents || !entry.after) throw Error("Missing Land payload");
      const file = lstatSync(join(tree, ...entry.path.split("/")));
      if (!file.isFile() || file.isSymbolicLink()) throw Error("Invalid Land payload");
      return { path: entry.path, base: entry.base, change: { kind: "write", contents: Uint8Array.from(contents), sha256: entry.after, executable: (file.mode & 0o111) !== 0 } };
    });
  };
  const records = scan();
  const signature = records => JSON.stringify(records.map(({ path, base, change }) => [path, base, change.kind, ...(change.kind === "write" ? [change.sha256, change.contents.length, change.executable] : [])]));
  const result = await capture(request, records);
  const current = lstatSync(stage, { bigint: true });
  if (!current.isDirectory() || current.isSymbolicLink() || current.dev !== identity.dev || current.ino !== identity.ino || realpathSync(stage) !== real || signature(scan()) !== signature(records)) throw Error("Land stage changed during capture");
  return result;
}

/** 🔗 Holds the captured checkout while its exact digest enters the issued retained overlay. */
export async function withLandCapturePreparationV1(request, directory, invocation, argv, control, body) {
  const { requireIssuedResourceControlInvocationV1 } = await import("@semio-tech/process/routing");
  requireIssuedResourceControlInvocationV1(control, invocation);
  const { withGuardedCheckoutSnapshotV1 } = await import("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
  const { withRetainedSourceCutPreparationOverlayV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts");
  control.signal.throwIfAborted();
  return captureLandStageV1({ ...request, signal: control.signal }, directory, (request, changes) =>
    withGuardedCheckoutSnapshotV1(request, changes, async capture => {
      requireIssuedResourceControlInvocationV1(control, invocation);
      control.signal.throwIfAborted();
      return withRetainedSourceCutPreparationOverlayV1(request.workspace, invocation, argv, capture.snapshot.digest, async (cut, overlay, phase) => {
        requireIssuedResourceControlInvocationV1(control, invocation);
        if (cut.sourceDigest !== capture.snapshot.digest) throw Error("Retained checkout digest changed");
        const result = await body(cut, overlay, phase, capture);
        requireIssuedResourceControlInvocationV1(control, invocation);
        control.signal.throwIfAborted();
        return result;
      });
    }));
}
