import { createHash } from "node:crypto";
import { releaseBrowserRevision } from "./📦️release-browser-revision.mjs";

export const evidenceFile = "site-release.json";
export const releaseUrl = "http://127.0.0.1:6081/";
export const proofOfConceptUrl = "http://127.0.0.1:6082/";
export const releaseJourneys = [
  "first-visit", "german", "no-default-language", "unsupported-browser", "insert-every-kind", "move", "text-styling", "text-field-commit",
  "find-long-text", "inspector-live-target", "inspector-draft-target", "inspector-draft-recovery", "title-close-guard", "note-title-crash-recovery", "checkpoint-storage-unavailable", "device-mark-storage-unavailable", "published-draft-undo",
  "tables", "images", "math", "pencil", "find", "arrange", "clipboard", "keyboard-only", "mobile-touch", "dark-mode",
  "widget-checklist", "widget-kanban", "widget-poll", "widget-timer", "widget-code", "widget-chart",
  "widget-bookmark", "widget-sticky-shape-frame", "widget-connector",
  "import-every-type", "import-and-reload", "import-large-files", "photo-import", "media-file-reload", "large-text", "large-assets", "large-asset-archive-reopen", "archive-5000", "refused-then-edit",
  "persistence-reload", "close-right-after-edit", "typing-before-arrival", "undo-after-reload",
  "two-tabs", "undo-two-tabs", "new-and-emptied", "delete-all-big", "confirm-dialogs", "corrupt-archive",
  "replace-keeps-everything", "example-preserves-empty-history", "export-all-formats", "ordinary-export-cancellation", "export-with-image", "export-png-stroke", "export-portable-name", "export-loss-notice", "export-json-reimport",
  "note-json-valid", "note-json-wrong-schema", "note-json-malformed", "note-json-generic-json", "note-json-owner", "note-json-paged", "note-json-paged-cancel",
  "offline-after-load", "offline-fresh-navigation", "warm-core-reload",
];

/** 🧾️ Hashes the sorted inventory of relative paths and file content digests. */
export function siteFingerprint(entries) {
  const inventory = [];
  for (const [path, bytes] of entries) inventory.push([path, createHash("sha256").update(bytes).digest("hex")]);
  inventory.sort(([left], [right]) => left < right ? -1 : left > right ? 1 : 0);
  return createHash("sha256").update(JSON.stringify(inventory)).digest("hex");
}


export const releaseBrowserMatrixFile = "browser-matrix-release.json";
export const releaseEvidenceDirectory = "verify-release";

const engines = ["chromium", "firefox", "webkit"];
const persistenceChecks = [
  "the edit reaches the device",
  "the text is there after a reload",
  "the whole document is identical after a reload",
  "a new tab opens the same document",
];

/** 🧭️ Verifies the production startup and persistence results for every supported engine. */
export function browserMatrixProblems(artifact, rows, revision = releaseBrowserRevision()) {
  return matrixProblems(artifact, rows, releaseUrl, "release", revision);
}

/** 🧪️ Checks that the exact prototype opens, saves and reloads in the supported engines. */
export function proofOfConceptProblems(artifact, rows) {
  return matrixProblems(artifact, rows, proofOfConceptUrl, "prototype");
}

function matrixProblems(artifact, rows, url, profile, revision) {
  const reports = Array.isArray(rows) ? rows : [];
  return engines.flatMap(engine => {
    const matches = reports.filter(row => row?.engine === engine);
    const [row] = matches;
    const valid = matches.length === 1 && row.url === url && row.identity?.profile === profile &&
      (revision === undefined || row.revision === revision) &&
      row.identity.artifact === artifact && row.startup === "editor" && Array.isArray(row.faults) && row.faults.length === 0 &&
      Array.isArray(row.checks) && row.checks.length === persistenceChecks.length &&
      persistenceChecks.every(name => row.checks.some(check => check?.name === name && check.passed === true));
    return valid ? [] : [`missing or failed browser matrix: ${engine}`];
  });
}

/** 🛂️ Checks the newest result of each required journey on the local release host. */
export function releaseProblems(artifact, names, reports, revision = releaseBrowserRevision()) {
  const current = new Map();
  for (const report of reports) {
    if (report?.artifact !== artifact || report.url !== releaseUrl || report.revision !== revision) continue;
    const at = Date.parse(report.at);
    if (!Number.isFinite(at)) continue;
    const passed = Number.isSafeInteger(report.passed) && report.passed > 0 && report.failed === 0 &&
      Array.isArray(report.faults) && report.faults.length === 0;
    const previous = current.get(report.name);
    if (!previous || at > previous.at || (at === previous.at && !passed)) current.set(report.name, { at, passed });
  }
  return names.flatMap(name => {
    const result = current.get(name);
    if (!result) return [`missing current result: ${name}`];
    return result.passed ? [] : [`journey failed: ${name}`];
  });
}


/** 🧩️ Selects one disjoint group from the required release cases. */
export function releaseJourneyShard(shard, journeys = releaseJourneys) {
  const match = /^([1-9][0-9]*)\/([1-9][0-9]*)$/.exec(shard);
  if (!match) throw new Error("Use a release shard like 1/2");
  const index = Number(match[1]);
  const count = Number(match[2]);
  if (index > count || count > journeys.length) throw new Error("Release shard must select a nonempty group");
  return journeys.filter((_, offset) => offset % count === index - 1);
}

export const releaseColdEditorFile = "cold-editor-transfer-release.json";

/** 📡️ Requires a completed, measured cold editor startup on the candidate artifact. */
export function coldEditorProblems(artifact, report, revision = releaseBrowserRevision()) {
  const summary = report?.summary;
  const valid = report?.url === releaseUrl && report.identity?.profile === "release" && report.revision === revision &&
    report.identity.artifact === artifact && Array.isArray(report.failures) && report.failures.length === 0 &&
    Number.isFinite(report.readyMs) && report.readyMs > 0 && Number.isFinite(report.endMs) && report.endMs >= report.readyMs &&
    Number.isSafeInteger(summary?.requests) && Number.isSafeInteger(summary.uniqueBeforeReady) &&
    summary.uniqueBeforeReady > 0 && summary.uniqueBeforeReady <= summary.requests &&
    Number.isSafeInteger(summary.knownBodyBytesBeforeReady) && summary.knownBodyBytesBeforeReady > 0 &&
    Number.isSafeInteger(summary.uniqueContentLengthBeforeReady) && summary.uniqueContentLengthBeforeReady >= 0;
  return valid ? [] : ["missing or failed cold editor transfer measurement"];
}
