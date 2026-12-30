import assert from "node:assert/strict";
import { readFileSync as read } from "node:fs";
import { test } from "node:test";

const root = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const source = path => read(`${root}/${path}`, "utf8");

test("editor refusals keep the stable diagnostic code and registered bilingual notices", () => {
    const labels = source("🚧️detail-faults/🦀️.rs");
    const localized = new Map(Array.from(labels.matchAll(/\("([^"]+)", "([^"]+)", "([^"]+)"\)/gu), ([, code, en, de]) => [code, [en, de]]));
    for (const code of ["sourcing.availability.whole", "sourcing.value.invalid-choice", "sourcing.text.too-long", "sourcing.caption.limit"]) {
        const pair = localized.get(code);
        assert.ok(pair, code);
        assert.notEqual(pair[0], pair[1], code);
    }
    assert.ok(labels.includes("FaultCode::new(code)"));
    assert.ok(source("🧩️sourcing-app/🦀️.rs").includes("detail_faults::NOTICES"));
    for (const command of ["🎮️commands/🎛️change-object-value/🦀️.rs", "🎮️commands/📦️change-object-availability/🦀️.rs", "🎮️commands/💬change-image-caption/🦀️.rs"]) {
        assert.match(source(command), /detail_fault\(/);
        assert.doesNotMatch(source(command), /Fault::from\("sourcing\./);
    }
});
