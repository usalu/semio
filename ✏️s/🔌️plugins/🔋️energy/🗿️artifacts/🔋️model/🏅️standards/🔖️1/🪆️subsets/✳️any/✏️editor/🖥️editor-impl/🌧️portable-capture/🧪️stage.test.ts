import { expect, test } from "bun:test";
import fixture from "./🧪️stage.json";

test("the neutral staging cases match the platform incremental UTF-8 decoder", () => {
    expect(fixture.capacity).toBe(4096);
    for (const row of fixture.cases) {
        const decoder = new TextDecoder("utf-8", {fatal: true});
        let text = "";
        let valid = true;
        try {
            for (const chunk of row.chunks) text += decoder.decode(Uint8Array.from(chunk), {stream: true});
            text += decoder.decode();
        } catch {valid = false;}
        expect(valid, row.name).toBe(row.valid);
        if (row.valid) expect(text, row.name).toBe(row.text);
    }
});
