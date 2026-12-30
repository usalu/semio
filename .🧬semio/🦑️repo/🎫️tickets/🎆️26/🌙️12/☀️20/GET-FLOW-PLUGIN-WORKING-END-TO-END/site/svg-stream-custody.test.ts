import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { SaxesParser } from "saxes";
import schema from "./svg-stream-custody.schema.json";
import fixture from "./svg-stream-custody.json";
import roots from "./svg-root-law.json";

function parse(chunks: Uint8Array[], namespaces: boolean) {
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const parser = new SaxesParser({ xmlns: namespaces });
  let root: { local: string; uri: string } | null = null;
  parser.on("opentag", tag => { if (!root) root = namespaces ? { local: tag.local, uri: tag.uri } : null; });
  try { for (const chunk of chunks) parser.write(decoder.decode(chunk, { stream: true })); parser.write(decoder.decode()).close(); return { valid: true, root }; }
  catch { return { valid: false, root: null }; }
}

test("stream-boundary and authority corpus has a closed schema", () => {
  const check = new Ajv({ strict: true }).compile(schema);
  expect(check(fixture)).toBe(true);
  expect(check({ ...fixture, extra: 1 })).toBe(false);
});

test("a namespace-aware third-party parser observes the same document at every byte boundary", () => {
  for (const name of fixture.documents) {
    const source = roots.cases.find(row => row.name === name)!;
    expect(source).toBeDefined();
    const bytes = Buffer.from(source.utf8Hex, "hex");
    const verify = (chunks: Uint8Array[]) => {
      const syntax = parse(chunks, false), namespaces = parse(chunks, true);
      expect(syntax.valid).toBe(source.wellFormedXml);
      expect(namespaces.valid).toBe(source.namespaceWellFormed);
      expect(namespaces.root).toEqual(source.expandedRoot);
      expect(Buffer.concat(chunks).equals(bytes)).toBe(true);
    };
    for (let cut = 0; cut <= bytes.length; cut++) verify([bytes.subarray(0, cut), bytes.subarray(cut)]);
    verify([...bytes].map(byte => Uint8Array.of(byte)));
  }
});

test("independent SQLite checks trusted generation and revision before continuing or publishing", () => {
  const db = new Database(":memory:");
  try {
    const check = db.query(`SELECT ?1=?4 AND ?2=?5 AND ?3=?6 AS matches`);
    for (const row of fixture.bindings) {
      const independent = check.get(row.issued.owner, row.issued.generation, row.issued.revision, row.current.owner, row.current.generation, row.current.revision) as { matches: number };
      expect(Boolean(independent.matches)).toBe(row.sameSource);
      expect(row.mayContinue).toBe(row.sameSource && !row.cancelled);
      expect(row.mayPublish).toBe(row.sameSource && !row.cancelled && row.complete && row.validSvg);
    }
  } finally { db.close(); }
});
