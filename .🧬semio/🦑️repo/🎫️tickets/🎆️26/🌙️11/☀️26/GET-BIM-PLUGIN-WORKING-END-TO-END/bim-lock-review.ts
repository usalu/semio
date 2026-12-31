import assert from "node:assert/strict";
import { createHash } from "node:crypto";

type LockReviewInput = Readonly<{
  planPin: string;
  closure: string;
  lockStagePins: readonly Readonly<{ id: string; sha256: string }>[];
  extra: readonly string[];
  omitted: readonly string[];
}>;
type LockReviewReport = LockReviewInput & Readonly<{
  reviewPin: string;
  approvedReviewPin: string | null;
  accepted: boolean;
}>;
const digest = /^[a-f0-9]{64}$/u;
const lockPath = (path: unknown): path is string => typeof path === "string" &&
  !/[\\:\u0000-\u001f]/u.test(path) && !path.split("/").some(part => !part || part === "." || part === "..") &&
  (path === "Cargo.lock" || path.endsWith("/Cargo.lock"));

/** 🔒 Computes the exact lock inventory review and records whether the differences were approved. */
export function describeBimLockReviewV1(input: LockReviewInput, reviewed?: string) {
  const { planPin, closure, lockStagePins, extra, omitted } = input;
  assert.ok(digest.test(planPin) && digest.test(closure) && Array.isArray(lockStagePins) && lockStagePins.length > 0 &&
    lockStagePins.every(row => typeof row?.id === "string" && row.id.length > 0 && digest.test(row.sha256)) &&
    new Set(lockStagePins.map(row => row.id)).size === lockStagePins.length, "Invalid native lock slices");
  assert.ok(Array.isArray(extra) && Array.isArray(omitted), "Invalid native lock differences");
  const paths = [...extra, ...omitted];
  assert.ok(paths.every(lockPath) && new Set(paths).size === paths.length, "Invalid native lock differences");
  const reviewPin = createHash("sha256").update(JSON.stringify([1, planPin, closure, lockStagePins, [...extra].sort(), [...omitted].sort()])).digest("hex");
  assert.ok(reviewed === undefined || reviewed === reviewPin, "The lock review pin does not match the exact current stage output");
  return { reviewPin, approvedReviewPin: reviewed ?? null, accepted: paths.length === 0 || reviewed === reviewPin };
}

/** 🪪 Requires the verifier's successful approval result before a frozen lock group may enter the candidate. */
export function assertApprovedBimLockReviewV1(report: LockReviewReport, pin: string): void {
  assert.ok(report.approvedReviewPin === null || typeof report.approvedReviewPin === "string", "Native lock approval was not recorded");
  const expected = describeBimLockReviewV1(report, report.approvedReviewPin ?? undefined);
  assert.ok(report.accepted === true && expected.accepted && report.reviewPin === expected.reviewPin && pin === expected.reviewPin,
    "Candidate requires the approved lock inventory");
}

/** 📁 Keeps rejected inventory reports separate and keys frozen review files by their lock output. */
export function bimLockReportNameV1(output: string, mode: string, frozen: boolean, accepted: boolean): string {
  assert.ok(/^[a-z0-9][a-z0-9-]{0,15}$/u.test(output) && ["pre-landing", "landed", "snapshot-selection"].includes(mode), "Invalid BIM lock report name");
  return `bim-lock-verification-${frozen ? `frozen-${output}-` : ""}${mode}${accepted ? "" : ".pending"}.json`;
}
