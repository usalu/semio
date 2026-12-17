import { lstat, mkdir, realpath } from "node:fs/promises";
import { isAbsolute, join, relative, resolve, sep } from "node:path";
import { readNativeCallerAuthorityV1 } from "@semio-tech/repo-lib/artifacts";
import { requireIssuedScriptInvocationV1 } from "@semio-tech/process/routing";

const ticket = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END";

/** 📍️ Keeps connected evidence inside its admitted generated directory. */
export async function connectedEvidencePathV1(output: string, name: string | undefined): Promise<string> {
  if (!name || isAbsolute(name)) throw new Error("Relative connected evidence path required");
  const segments = name.split(/[\\/]/u);
  if (segments.length !== 2 || segments.some(segment => !segment || segment === "." || segment === ".." || segment.includes(":"))) throw new Error("Two literal connected evidence segments required");
  const path = join(output, ...segments), part = relative(output, path);
  if (path.length > 256 || !part || part === ".." || part.startsWith(".." + sep) || isAbsolute(part)) throw new Error("Contained connected evidence path required");
  const [parent, leaf] = segments, outputBefore = await lstat(output, { bigint: true });
  if (!outputBefore.isDirectory() || outputBefore.isSymbolicLink() || await realpath(output) !== output) throw new Error("Physical connected output required");
  const directory = join(output, parent!), before = await lstat(directory, { bigint: true });
  if (!before.isDirectory() || before.isSymbolicLink() || await realpath(directory) !== directory) throw new Error("Physical private connected directory required");
  await mkdir(join(directory, leaf!));
  const after = await lstat(directory, { bigint: true }), outputAfter = await lstat(output, { bigint: true }), evidence = await lstat(path, { bigint: true });
  if (before.dev !== after.dev || before.ino !== after.ino || outputBefore.dev !== outputAfter.dev || outputBefore.ino !== outputAfter.ino || !evidence.isDirectory() || evidence.isSymbolicLink() || await realpath(path) !== path) throw new Error("Connected evidence custody changed");
  return path;
}

/** 🧷️ Resolves the original ticket output under the issued caller and its physical ticket implementation. */
export async function pdfTicketOutputV1(invocation: Parameters<typeof requireIssuedScriptInvocationV1>[0], implementation: string): Promise<string> {
  requireIssuedScriptInvocationV1(invocation);
  const authority = readNativeCallerAuthorityV1(invocation.capabilities);
  const origin = authority.repositoryRoot, code = authority.codeRoot;
  if (resolve(origin) !== origin || resolve(code) !== code || await realpath(origin) !== origin || await realpath(code) !== code || implementation !== join(code, ticket) || await realpath(implementation) !== implementation) throw new Error("Physical issued connected ticket implementation required");
  const original = join(origin, ticket), output = join(original, "🗑️generated");
  if (await realpath(original) !== original || await realpath(output) !== output || !(await lstat(output)).isDirectory()) throw new Error("Physical original connected ticket output required");
  requireIssuedScriptInvocationV1(invocation);
  return output;
}
