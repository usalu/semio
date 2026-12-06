import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {parse} from "@iarna/toml";
import {cargoWorkspaceDuplicateEntriesV1, dedupeCargoWorkspaceEntriesV1, parseCargoWorkspaceContribution} from "../../🟦️.ts";
import rows from "../🧫️fixtures/🧽️dedupe/🔣️.json" with {type:"json"};

for (const row of rows) test(`workspace duplicate entries: ${row.id}`, () => {
    expect(cargoWorkspaceDuplicateEntriesV1(row.manifest)).toEqual(row.duplicates);
    const after = dedupeCargoWorkspaceEntriesV1(row.manifest);
    expect(after).toBe(row.deduped);
    expect(dedupeCargoWorkspaceEntriesV1(after)).toBe(after);
    expect(cargoWorkspaceDuplicateEntriesV1(after)).toEqual([]);
    const workspace = (parse(after) as any).workspace;
    expect(new Set(workspace.members).size).toBe(workspace.members.length);
    expect(workspace.members).toEqual([...new Set((parse(row.manifest) as any).workspace.members)]);
    const strict = () => parseCargoWorkspaceContribution({schemaVersion: 1, members: (parse(row.manifest) as any).workspace.members, exclude: []});
    if (row.duplicates.some(entry => entry.startsWith("members"))) expect(strict).toThrow("Duplicate Cargo workspace members");
    else expect(strict).not.toThrow();
});

test("the repository root manifest lists every workspace member and exclusion once", () => {
    const text = readFileSync(resolve(import.meta.dirname, "../../../../../../../../Cargo.toml"), "utf8");
    expect(cargoWorkspaceDuplicateEntriesV1(text)).toEqual([]);
});
