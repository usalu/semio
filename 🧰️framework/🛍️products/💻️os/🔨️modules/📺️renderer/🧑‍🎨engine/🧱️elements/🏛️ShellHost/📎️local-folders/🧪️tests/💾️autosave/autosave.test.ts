/** 💾️ LAW: a program's document is persisted local-only without a gesture, so a reload restores its committed edits. Language-agnostic corpus `🔣️.json`.
 * @see ../../🟦️.tsx */
import { describe, expect, it } from "bun:test";
import corpus from "./🔣️.json" with { type: "json" };
import { localFolderAutoPersistenceV1, localFolderProgramIdentityV1, localFolderSupersededBindingsV1 } from "../../🟦️.tsx";
import type { LocalFolderBinding } from "@semio-tech/framework/config/mutations";

describe("the autosave decision of a program document", () => {
  for (const row of corpus.rows) {
    it(row.name, () => {
      const bindings = { bindings: row.bindings.map((index) => corpus.bindings[index] as LocalFolderBinding) };
      const identity = row.identity === null ? null : { documentId: row.identity, ...corpus.program };
      const decision = localFolderAutoPersistenceV1(row.dataDir ?? undefined, bindings, identity, new Set(row.attached), "holdsDocument" in row && row.holdsDocument === true);
      const shape = decision === null ? null : decision.kind === "reconnect" ? { kind: decision.kind, documentId: decision.binding.documentId } : decision;
      expect<unknown>(shape).toEqual(row.decision);
    });
  }
});

describe("the identity of the focused program", () => {
  for (const row of corpus.identityReads) {
    it(row.name, () => {
      const identity = { documentId: "01-old", ...corpus.program };
      expect(localFolderProgramIdentityV1({ program: row.readOf, identity }, row.program)).toEqual(row.used ? identity : null);
    });
  }
});

describe("the remembered folders a new attachment supersedes", () => {
  for (const row of corpus.supersedingAttachments) {
    it(row.name, () => {
      const bindings = { bindings: row.bindings.map((index) => corpus.bindings[index] as LocalFolderBinding) };
      const attached: LocalFolderBinding = { documentId: row.documentId, ...corpus.program, folder: { kind: "path", path: row.path } };
      expect(localFolderSupersededBindingsV1(bindings, attached, "/data")).toEqual(row.superseded);
    });
  }
});
