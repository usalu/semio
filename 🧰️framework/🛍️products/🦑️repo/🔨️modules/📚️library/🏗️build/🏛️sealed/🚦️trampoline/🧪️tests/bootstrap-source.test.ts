//! 🧪️ Verifies the source interfaces used before workspace dependencies are installed.
import { expect, test } from "bun:test";
import { readFileSync, realpathSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { findBuildDoorRootV1 } from "../../../🚪️door/🟦️.ts";
import fixture from "./🔣️bootstrap-source.json" with {type:"json"};

test("sealed bootstrap uses the authored lease export before workspace binding", () => {
    const root = findBuildDoorRootV1(import.meta.dirname);
    expect(fixture.version).toBe(1);
    for (const row of fixture.cases) {
        const source = join(root, row.source);
        const manifest = join(root, row.package);
        const owner = JSON.parse(readFileSync(manifest, "utf8"));
        const expected = realpathSync(resolve(dirname(manifest), owner.exports[row.export]));
        const imports = Array.from(readFileSync(source, "utf8").matchAll(/\bfrom\s+["']([^"']+)["']/gu), match => match[1]!);
        expect(imports).not.toContain(owner.name + row.export.slice(1));
        expect(imports.filter(specifier => specifier.startsWith("."))
            .some(specifier => realpathSync(resolve(dirname(source), specifier)) === expected)).toBe(true);
    }
});
