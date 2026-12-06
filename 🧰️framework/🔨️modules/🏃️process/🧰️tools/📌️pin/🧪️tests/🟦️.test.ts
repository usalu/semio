import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { readToolSourceV1 } from "../🟦️.ts";
import { requirePinnedTestToolV1 } from "../../../🧪️testing/🧰️toolchain/🟦️.ts";
import fixture from "./snapshot.json";
import tomlCases from "./toml-string-fields.json";

test("one inventory resolves all pins from the captured document", () => {
    const db = new Database(":memory:");
    try {
        db.exec("create table documents (file text primary key, body text)");
        const publish = db.prepare("insert or replace into documents values (?, ?)");
        publish.run(fixture.file, JSON.stringify(fixture.initial));
        db.exec("create temp table inventory as select * from documents");
        publish.run(fixture.file, JSON.stringify(fixture.updated));
        const values = db.query("select json_extract(i.body, '$.minimum') as captured, json_extract(d.body, '$.minimum') as current from inventory i join documents d using(file)").get();
        expect(values).toEqual({captured: fixture.initial.minimum, current: fixture.updated.minimum});
    } finally {
        db.close();
    }
});

test("inventory reads only the selected TOML string", () => {
    const oracle = fileURLToPath(new URL("../../../🏗️build/🌡️host-capacity/🧪️tests/🦀️cargo-grant/🐍️oracle/🐍️.py", import.meta.url));
    const result = spawnSync(requirePinnedTestToolV1("python"), ["-I", oracle], {
        input: JSON.stringify({toolPins: tomlCases}), encoding: "utf8",
    });
    expect(result.status, result.stderr).toBe(0);
    const {toolPins} = JSON.parse(result.stdout) as {toolPins: (string | null)[]};
    expect(toolPins).toEqual(tomlCases.map(row => row.value));
    for (const [index, row] of tomlCases.entries()) {
        const source = {file: "rust-toolchain.toml", format: "toml", table: row.table, key: row.key} as const;
        expect(readToolSourceV1(source, ".", {read: () => row.source}), row.name).toBe(toolPins[index]!);
    }
});
