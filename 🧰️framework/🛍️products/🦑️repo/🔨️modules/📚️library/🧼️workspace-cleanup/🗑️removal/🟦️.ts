import { auditLocalOutputV1, localOutputVerdictTextV1, refuseForeignLocalOutputRemovalV1, type LocalOutputAuditRowV1, type LocalOutputReasonV1 } from "../🏠️local-outputs/🟦️.ts";
import { generatedOutputHasLiveLease } from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🦀️laws/🟦️.ts";
import { existsSync, rmSync } from "node:fs";
import { relative, resolve, sep } from "node:path";
import {
  cleanBuildArtifactRemovals,
  cleanGitTrackedFiles,
  cleanCollectMisplaced,
  cleanCollectRootTransient,
  cleanCollectWindowsIllegal,
  cleanDedupePreferDeepest,
  cleanDiscoverTicketFolders,
  cleanDiscoverTicketRoots,
  cleanOversizedIgnoredRemovals,
  cleanTicketGeneratedOutputRemovals,
  cleanCollectRustIncrementalRemovals,
} from "../🔍️candidate-discovery/🟦️.ts";
import {
  CLEAN_PROTECTION_VIEW,
  cleanManagedStoragePrefixes,
  type CleanRemoval,
  cleanIntersectsProtected,
  cleanIsInsideTicketGeneratedOutput,
  cleanIsNativeImagePath,
  cleanOpenTicketGeneratedOutputProtection,
  cleanOpenTicketProtection,
  cleanProjectRemovals,
  cleanProtectedPrefixes,
  cleanRemovalProtection,
  cleanTicketFolderForPath,
  CLEAN_RUST_INCREMENTAL_MAX_BYTES,
  cleanIsRustIncrementalRemovalPath,
  cleanRustIncrementalHasWorkingSession,
  cleanRustIncrementalSearchRoots,
} from "../🛡️protection/🟦️.ts";

const CLEAN_ACTOR = "workspace-cleanup";

function cleanAuditRemoval(root: string, abs: string, outcome: LocalOutputAuditRowV1["outcome"], reason: LocalOutputReasonV1, dry: boolean, message = ""): void {
  const path = relative(root, abs).split(sep).join("/");
  const text = (language: "en" | "de") => outcome === "failed" ? `${path}: ${message}` : localOutputVerdictTextV1(path, { allow: outcome === "removed" || outcome === "would-remove", reason }, null, language);
  auditLocalOutputV1(root, { version: 1, at: new Date().toISOString(), actor: CLEAN_ACTOR, path, outcome, reason, dryRun: dry, text: { en: text("en"), de: text("de") } });
}

/** 🗑️ Removes one path when every guard allows it and audits the decision; nothing inside the folder of a ticket that is not closed is ever removed. */
export function cleanRemovePath(root: string, abs: string, dry: boolean, protectedPrefixes: readonly string[], allowWindowsIllegal = false, allowCargoIncremental = false): boolean {
  if (refuseForeignLocalOutputRemovalV1(root, abs, CLEAN_ACTOR) !== undefined) return false;
  const refuse = (reason: LocalOutputReasonV1): false => { cleanAuditRemoval(root, abs, "refused", reason, dry); return false; };
  if (cleanIntersectsProtected(abs, cleanManagedStoragePrefixes(root)) || cleanIsNativeImagePath(abs)) return refuse("protected");
  if (cleanOpenTicketProtection(root, abs).length !== 0 || cleanOpenTicketGeneratedOutputProtection(root, abs).length !== 0) return refuse("open-ticket");
  if (allowCargoIncremental) {
    if (!cleanIsRustIncrementalRemovalPath(root, abs, cleanRustIncrementalSearchRoots(root)) || cleanRustIncrementalHasWorkingSession(abs)) return refuse("protected");
  } else {
    if (cleanIntersectsProtected(abs, protectedPrefixes) || cleanRemovalProtection(root, abs, CLEAN_PROTECTION_VIEW, cleanIsInsideTicketGeneratedOutput(root, abs) ? "unlink" : "protect").length !== 0) return refuse("protected");
    if (cleanTicketFolderForPath(root, abs) !== undefined && generatedOutputHasLiveLease(abs)) return refuse("protected");
  }
  if (allowWindowsIllegal && !allowCargoIncremental) {
    const indexed = cleanGitTrackedFiles(root, relative(root, abs));
    if (indexed === undefined || indexed.size) return refuse("protected");
  }
  if (dry) { cleanAuditRemoval(root, abs, "would-remove", "cleaned", true); return true; }
  try {
    if (existsSync(abs)) rmSync(abs, { recursive: true, force: true });
  } catch (error) {
    cleanAuditRemoval(root, abs, "failed", "protected", false, String((error as Error)?.message ?? error).slice(0, 200));
    throw error;
  }
  cleanAuditRemoval(root, abs, "removed", "cleaned", false);
  return true;
}
export function runWorkspaceClean(root: string, dry: boolean, rustIncrementalMaxBytes = CLEAN_RUST_INCREMENTAL_MAX_BYTES): { removals: CleanRemoval[]; skippedProtected: string[] } {
  const protectedPrefixes = cleanProtectedPrefixes(root);
  const ticketRoots = cleanDiscoverTicketRoots(root);
  const ticketFolders = ticketRoots.flatMap(cleanDiscoverTicketFolders);
  const skippedProtected = protectedPrefixes.filter((p) => existsSync(p)).map((p) => relative(root, p) || p);
  const pending: CleanRemoval[] = [];
  pending.push(...cleanCollectMisplaced(root, protectedPrefixes));
  pending.push(...cleanCollectRootTransient(root, protectedPrefixes));
  pending.push(...cleanCollectWindowsIllegal(root, protectedPrefixes));
  pending.push(...cleanOversizedIgnoredRemovals(root, protectedPrefixes));
  for (const ticketFolder of ticketFolders) {
    pending.push(...cleanTicketGeneratedOutputRemovals(root, ticketFolder, protectedPrefixes));
  }
  pending.push(...cleanBuildArtifactRemovals(root, protectedPrefixes));
  pending.push(...cleanCollectRustIncrementalRemovals(root, rustIncrementalMaxBytes));
  const candidates = cleanProjectRemovals(root, pending, protectedPrefixes, CLEAN_PROTECTION_VIEW, (path) => skippedProtected.push(relative(root, path) || path));
  const removals: CleanRemoval[] = [];
  for (const row of candidates) {
    if (cleanRemovePath(root, resolve(root, row.path), dry, protectedPrefixes, row.kind === "windows-illegal", row.kind === "cargo-incremental")) removals.push(row);
    else skippedProtected.push(row.path);
  }
  return { removals, skippedProtected };
}
