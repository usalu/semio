/** 🧵️ The independent twin of the long-text receiving law: the corpus lengths straddle one copy grant and name real base64 packed values. */
import { describe, expect, test } from "bun:test";
import corpus from "./🧫️fixtures/🧵️long-text/🔣️.json";

describe("original receiving long text", () => {
    test("the lengths straddle one copy grant", () => {
        expect(corpus.lengths.slice(0, 3)).toEqual([corpus.copyGrant - 1, corpus.copyGrant, corpus.copyGrant + 1]);
    });

    for (const { cells, bytes, characters } of corpus.packedCells) {
        test(`${cells} two-byte cells pack to ${characters} characters`, () => {
            expect(bytes).toBe(cells * 2);
            expect(Buffer.alloc(bytes).toString("base64").length).toBe(characters);
            expect(corpus.lengths).toContain(characters);
        });
    }
});
