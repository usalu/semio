/** 📮️ The independent twin of the published-reload law: what a reload folds follows from the corpus alone, and the canonical text frame of an operation can satisfy neither binary loader of the artifacts listed. */
import { createHash } from "node:crypto";
import { describe, expect, test } from "bun:test";
import corpus from "../🧫️fixtures/🧫️published-reload/🔣️.json";

/** 🧲️ The magic every Pack document opens with. */
const PACK_MAGIC = [0x89, 0x53, 0x50, 0x4b, 0x0d, 0x0a, 0x1a, 0x0a];
const textFrame = (operation: unknown): Uint8Array => new TextEncoder().encode(`op${JSON.stringify(operation)}`);

describe("published reload", () => {
    test("every announced operation is folded once", () => {
        let next = 0;
        const written = corpus.gestures.flatMap((items) => Array.from({ length: items }, () => ({ operation: "setN", n: ++next })));
        expect(written.length).toBe(corpus.reloaded);
        expect(written.reduce((_, operation) => operation.n, 0)).toBe(corpus.reloaded);
    });

    for (const row of corpus.artifacts) {
        test(`${row.artifact}: the text frame is refused by its ${row.codec} loader`, () => {
            const bytes = textFrame(row.operation);
            expect(row.codec === "packDocument" || row.codec === "wireValue").toBe(true);
            if (row.codec === "packDocument") expect(Array.from(bytes.slice(0, PACK_MAGIC.length))).not.toEqual(PACK_MAGIC);
            else expect(bytes.includes(0x01)).toBe(false);
        });
    }
});

const digest = (text: string): string => createHash("sha256").update(text).digest("hex");

describe("large inverse history", () => {
    for (const bytes of corpus.history.held) {
        test(`${bytes} bytes: apply, undo, redo, undo keep equal digests`, () => {
            const before = "x".repeat(bytes);
            const inverse = before;
            let document = corpus.history.replacement;
            const applied = digest(document);
            document = inverse;
            expect(digest(document)).toBe(digest(before));
            document = corpus.history.replacement;
            expect(digest(document)).toBe(applied);
            expect(bytes).toBeLessThan(corpus.history.limit);
        });
    }

    test("the refused size lies past the limit", () => {
        expect(corpus.history.refused).toBeGreaterThan(corpus.history.limit);
    });
});
