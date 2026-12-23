type TestSource = { readonly directory: string; readonly url: string };

/** 📥️ Holds the TypeScript twin of the history load record to the neutral corpus. */
export async function registerHistoryLoadTests(vitest: NonNullable<ImportMeta["vitest"]>, source: TestSource, dependencies: Pick<typeof import("../../🟦️.ts"), "encodeHistoryLoad" | "peekHistoryLoad" | "historyLoadIsDue">): Promise<void> {
  const { encodeHistoryLoad, peekHistoryLoad, historyLoadIsDue } = dependencies;
  const { describe, expect, it } = vitest;
  const { readFile } = await import("node:fs/promises");
  const { dirname, join } = await import("node:path");
  const { fileURLToPath } = await import("node:url");

  type Header = Readonly<{ redo: boolean; head: string | null; edits: number }>;
  type Fixture = Readonly<{
    cases: readonly Readonly<{ id: string; payloadHex: string; load?: Header & Readonly<{ archiveBytes: number; archiveHex: string }> }>[];
    due: readonly Readonly<{ id: string; header: Header; head: string | null; edits: number; due: boolean }>[];
  }>;
  const fixture = JSON.parse(await readFile(join(dirname(fileURLToPath(source.url)), "🔗️causal/🧪️tests/🧫️fixtures/🧫️history-load/🔣️.json"), "utf8")) as Fixture;
  const bytes = (hex: string): Uint8Array => new Uint8Array(Buffer.from(hex, "hex"));

  const { default: Ajv } = await import("ajv");
  const schema = JSON.parse(await readFile(join(dirname(fileURLToPath(source.url)), "🔗️causal/🔀️transition/📥️load/🧬️schema/🔣️.json"), "utf8")) as object;

  describe("history load", () => {
    it("matches the neutral schema", () => {
      expect(new Ajv({ strict: false }).compile(schema)(fixture)).toBe(true);
    });

    it("encodes every record and reads its header back without the archive", () => {
      for (const row of fixture.cases) {
        if (!row.load) {
          expect(peekHistoryLoad(bytes(row.payloadHex)), row.id).toBeNull();
          continue;
        }
        const { redo, head, edits, archiveBytes, archiveHex } = row.load;
        expect(Buffer.from(encodeHistoryLoad({ redo, head, edits, archiveBytes, archive: bytes(archiveHex) })).toString("hex"), row.id).toBe(row.payloadHex);
        expect(peekHistoryLoad(bytes(row.payloadHex)), row.id).toEqual({ redo, head, edits });
      }
    });

    it("is due only back at the recorded head, and for a redo only with the recorded edit count", () => {
      for (const row of fixture.due) expect(historyLoadIsDue(row.header, row.head, row.edits), row.id).toBe(row.due);
    });
  });
}
