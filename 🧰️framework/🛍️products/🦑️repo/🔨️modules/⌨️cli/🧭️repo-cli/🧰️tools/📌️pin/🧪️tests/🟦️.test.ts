import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./snapshot.json";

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
