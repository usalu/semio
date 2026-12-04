/** 🧩️ ProgramSnapshot diff schema: the parsers of the vocabulary every register shares (enums and common value objects). */
import { architectProgramDiffGuardArray, architectProgramDiffGuardClosed, architectProgramDiffGuardMember, architectProgramDiffGuardObject, architectProgramDiffGuardString } from "../🛡️guard/🟦️.ts";

export type LifecycleStatus = "draft" | "proposed" | "underReview" | "validated" | "approved" | "rejected" | "deferred" | "superseded" | "archived" | "open" | "closed" | "atRisk" | "blocked" | "inProgress" | "complete";

export function parseLifecycleStatus(value: unknown, at = "$"): LifecycleStatus {
  return architectProgramDiffGuardMember(value, `${at}`, ["draft", "proposed", "underReview", "validated", "approved", "rejected", "deferred", "superseded", "archived", "open", "closed", "atRisk", "blocked", "inProgress", "complete"] as const);
}

export interface Ownership {
  readonly ownerId: string | null;
  readonly authorityId: string | null;
  readonly consultantIds: readonly string[];
  readonly participantIds: readonly string[];
}

export function parseOwnership(value: unknown, at = "$"): Ownership {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["ownerId", "authorityId", "consultantIds", "participantIds"]);
  return {
    ownerId: (row["ownerId"] === null ? null : architectProgramDiffGuardString(row["ownerId"], `${at}.ownerId`)),
    authorityId: (row["authorityId"] === null ? null : architectProgramDiffGuardString(row["authorityId"], `${at}.authorityId`)),
    consultantIds: architectProgramDiffGuardArray(row["consultantIds"], `${at}.consultantIds`).map((item, index) => architectProgramDiffGuardString(item, `${at}.consultantIds[${index}]`)),
    participantIds: architectProgramDiffGuardArray(row["participantIds"], `${at}.participantIds`).map((item, index) => architectProgramDiffGuardString(item, `${at}.participantIds[${index}]`)),
  };
}

export type Priority = "mandatory" | "essential" | "preferred" | "optional" | "deferred" | "prohibited";

export function parsePriority(value: unknown, at = "$"): Priority {
  return architectProgramDiffGuardMember(value, `${at}`, ["mandatory", "essential", "preferred", "optional", "deferred", "prohibited"] as const);
}

export interface TaggedNote {
  readonly tag: string;
  readonly text: string;
}

export function parseTaggedNote(value: unknown, at = "$"): TaggedNote {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["tag", "text"]);
  return {
    tag: architectProgramDiffGuardString(row["tag"], `${at}.tag`),
    text: architectProgramDiffGuardString(row["text"], `${at}.text`),
  };
}

export interface TextField {
  readonly text: string;
  readonly format?: string;
}

export function parseTextField(value: unknown, at = "$"): TextField {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["text", "format"]);
  return {
    text: architectProgramDiffGuardString(row["text"], `${at}.text`),
    format: row["format"] === undefined ? undefined : architectProgramDiffGuardString(row["format"], `${at}.format`),
  };
}

export interface TimestampMeta {
  readonly created: string;
  readonly updated: string;
  readonly createdBy?: string;
  readonly updatedBy?: string;
}

export function parseTimestampMeta(value: unknown, at = "$"): TimestampMeta {
  const row = architectProgramDiffGuardClosed(architectProgramDiffGuardObject(value, at), at, ["created", "updated", "createdBy", "updatedBy"]);
  return {
    created: architectProgramDiffGuardString(row["created"], `${at}.created`),
    updated: architectProgramDiffGuardString(row["updated"], `${at}.updated`),
    createdBy: row["createdBy"] === undefined ? undefined : architectProgramDiffGuardString(row["createdBy"], `${at}.createdBy`),
    updatedBy: row["updatedBy"] === undefined ? undefined : architectProgramDiffGuardString(row["updatedBy"], `${at}.updatedBy`),
  };
}

export type ValidationStatus = "pending" | "passed" | "failed" | "waived" | "deferred";

export function parseValidationStatus(value: unknown, at = "$"): ValidationStatus {
  return architectProgramDiffGuardMember(value, `${at}`, ["pending", "passed", "failed", "waived", "deferred"] as const);
}
