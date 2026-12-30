/** 💾️ LAW: a program's document is persisted local-only without a gesture, so a reload restores its committed edits. Language-agnostic corpus `🔣️.json`.
 * @see ../../🟦️.tsx */
import { describe, expect, it } from "bun:test";
import { Database } from "bun:sqlite";
import corpus from "./🔣️.json" with { type: "json" };
import { folderAutosaveRefusalV1, localFolderAutoPersistenceV1, localFolderBootRestoresV1, localFolderIdentityReadableV1, localFolderProgramIdentityV1, localFolderSupersededBindingsV1 } from "../../🟦️.tsx";
import type { LocalFolderBinding } from "@semio-tech/framework/config/mutations";

describe("the autosave decision of a program document", () => {
  const browserLibraryOracle = new Database(":memory:", { strict: true }).query<{ allowed: number }, [number]>("SELECT CASE WHEN ? = 1 THEN 0 ELSE 1 END AS allowed");
  for (const row of corpus.rows) {
    it(row.name, () => {
      const bindings = { bindings: row.bindings.map((index) => corpus.bindings[index] as LocalFolderBinding) };
      const identity = row.identity === null ? null : { documentId: row.identity, ...corpus.program };
      const browserLibrary = "browserLibrary" in row && row.browserLibrary === true;
      const decision = localFolderAutoPersistenceV1(row.dataDir ?? undefined, bindings, identity, new Set(row.attached), "holdsDocument" in row && row.holdsDocument === true, "last" in row ? row.last : null, browserLibrary);
      if (browserLibrary) expect(Number(decision !== null)).toBe(browserLibraryOracle.get(1)?.allowed);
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

describe("a stored copy against a boot example still loading", () => {
  for (const row of corpus.bootAttachments) {
    it(row.name, () => {
      expect(localFolderIdentityReadableV1(row.pluginId, row.instanceId, row.exampleLoading)).toBe(row.readable);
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

describe("a saved document against the boot example", () => {
  const saved: LocalFolderBinding = { documentId: "01-saved", ...corpus.program, folder: { kind: "path", path: "/data/os/autosave/saved" } };
  it("wins at every start, whatever identity the freshly booted program has", () => {
    const bindings = { bindings: [saved] };
    expect(localFolderBootRestoresV1("/data", bindings, corpus.program)).toBe(true);
    expect(localFolderAutoPersistenceV1("/data", bindings, { documentId: "boot-live", ...corpus.program }, new Set())).toEqual({ kind: "reconnect", binding: saved });
  });
  it("leaves the boot example to a start with nothing saved", () => {
    expect(localFolderBootRestoresV1("/data", { bindings: [] }, corpus.program)).toBe(false);
    expect(localFolderBootRestoresV1("/data", { bindings: [saved] }, { ...corpus.program, appId: "another" })).toBe(false);
    expect(localFolderBootRestoresV1(undefined, { bindings: [saved] }, corpus.program)).toBe(false);
  });
});

describe("folder autosave in a static site", () => {
  it("is refused with a sentence in the reader's language where the page has no document library, and only there", () => {
    expect(folderAutosaveRefusalV1(true, false, "en")).toContain("cannot save");
    expect(folderAutosaveRefusalV1(true, false, "de")).toContain("nicht speichern");
    expect(folderAutosaveRefusalV1(true, true, "en")).toBeNull();
    expect(folderAutosaveRefusalV1(false, false, "en")).toBeNull();
  });
});
