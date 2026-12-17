import { realpath } from "node:fs/promises";

/** 🧭 Checks the physical roots after the retained source and caller owners have authenticated them. */
export async function assertNativeTrirootV1(authority, retained, requested) {
  const [workspace, code, source, retainedWorkspace, requestedWorkspace, requestedCode, requestedSource] = await Promise.all(
    [authority.repositoryRoot, authority.codeRoot, retained.sourceRoot, retained.workspace, requested.workspace, requested.codeRoot, requested.sourceRoot].map(path => realpath(path)),
  );
  if (workspace !== requestedWorkspace || code !== requestedCode || source !== requestedSource || retainedWorkspace !== workspace || retained.sourceDigest !== requested.sourceDigest) throw new Error("Native Cargo roots differ from authenticated owners");
  return Object.freeze({ workspace, codeRoot: code, sourceRoot: source });
}
