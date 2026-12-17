/** 🧾️ Checks the graph frame manifest fixture against SQLite’s first-writer rule. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import cases from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/🧪️tests/frame-manifest-identity.json";

for (const row of cases) {
    test(row.name, () => {
        using db = new Database(":memory:");
        db.exec("CREATE TABLE manifest (slot INTEGER PRIMARY KEY CHECK (slot = 1), digest TEXT NOT NULL)");
        const remember = db.query("INSERT OR IGNORE INTO manifest VALUES (1, ?)");
        const matches = db.query<{ matched: 0 | 1 }, [string]>("SELECT digest = ? AS matched FROM manifest WHERE slot = 1");
        if (row.sealed !== undefined) remember.run(row.sealed);
        expect(row.heads.map(head => {
            remember.run(head);
            return matches.get(head)?.matched === 1;
        })).toEqual(row.admitted);
    });
}
