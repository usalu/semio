import { join } from "node:path";
import { isGeneratedDirectoryName } from "../../⚡️caching/🟦️.ts";
import { projectionByteCompare } from "../🧱️path-projection-contracts/🟦️.ts";
import { POLICY_SKIP_DIRS, POLICY_SOURCE_OPERATIONS, policySourceDirectory, type PolicySourceOperations } from "../📖️source-access/🟦️.ts";

export type PolicySourceWalkIssue = Readonly<{ path: string; state: "unreadable" | "symlink" | "not-directory" }>;

export type PolicySourceWalk = Readonly<{ files: readonly string[]; issues: readonly PolicySourceWalkIssue[] }>;

/** 🔗️ A link to a regular file the predicate rejects names no candidate source and hides none, so it is not evidence. */
function fileLinkTarget(path: string, operations: PolicySourceOperations): boolean {
  try { return operations.stat?.(path).isFile === true; } catch { return false; }
}

/** 🚶️ Walks admitted directories for matching files without following links or collapsing unavailable evidence; a policy-declared
 * generated directory (`🗑️generated`, `⚡️cache`, …) is disposable output, never source evidence, so the walk never enters it and
 * nothing inside it (a test run's linked fixture, say) can abort the walk. */
export function policyWalkRelFileSources(
  repoRoot: string,
  relRoots: readonly string[],
  pred: (relPath: string, name: string) => boolean,
  skipDir?: (relDir: string, name: string) => boolean,
  operations: PolicySourceOperations = POLICY_SOURCE_OPERATIONS,
): PolicySourceWalk {
  const files = new Set<string>(),
    issues = new Map<string, PolicySourceWalkIssue>();
  const walk = (relDir: string): void => {
    const source = policySourceDirectory(repoRoot, relDir, operations);
    if (source.state === "missing") return;
    if (source.state !== "directory") {
      issues.set(relDir, { path: relDir, state: source.state });
      return;
    }
    for (const entry of source.entries) {
      const childRel = relDir ? `${relDir}/${entry.name}` : entry.name;
      if (!entry.isFile && isGeneratedDirectoryName(entry.name)) continue;
      if (entry.isSymbolicLink && (POLICY_SKIP_DIRS.has(entry.name) || entry.name.startsWith("."))) continue;
      if (entry.isSymbolicLink) {
        if (!pred(childRel, entry.name) && fileLinkTarget(join(repoRoot, childRel), operations)) continue;
        issues.set(childRel, { path: childRel, state: "symlink" });
        continue;
      }
      if (entry.isDirectory) {
        if (POLICY_SKIP_DIRS.has(entry.name) || entry.name.startsWith(".") || skipDir?.(childRel, entry.name)) continue;
        walk(childRel);
      } else if (entry.isFile && pred(childRel, entry.name)) files.add(childRel);
    }
  };
  for (const root of relRoots) walk(root);
  return { files: [...files].sort(projectionByteCompare), issues: [...issues.values()].sort((left, right) => projectionByteCompare(left.path, right.path)) };
}

/** 🛑 Retains the established file-list API while failing closed for non-missing source evidence. */
export function policyWalkRelFiles(
  repoRoot: string,
  relRoots: readonly string[],
  pred: (relPath: string, name: string) => boolean,
  skipDir?: (relDir: string, name: string) => boolean,
  operations: PolicySourceOperations = POLICY_SOURCE_OPERATIONS,
): string[] {
  const result = policyWalkRelFileSources(repoRoot, relRoots, pred, skipDir, operations),
    issue = result.issues[0];
  if (issue) throw new Error(`Policy source path ${issue.path} is ${issue.state}.`);
  return [...result.files];
}
