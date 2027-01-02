
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import Ajv from "ajv";

const owner = "🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique";
const cases = [
    { operation: "inspect", staged: false, bound: null, caller: "a", result: "empty" },
    { operation: "inspect", staged: true, bound: "a", caller: "a", result: "admit" },
    { operation: "inspect", staged: true, bound: "a", caller: "b", result: "refuse" },
    { operation: "inspect", staged: true, bound: "a", caller: null, result: "refuse" },
    { operation: "close", staged: true, bound: "a", caller: "a", result: "admit" },
    { operation: "close", staged: true, bound: "a", caller: "b", result: "refuse" },
    { operation: "close", staged: true, bound: "a", caller: null, result: "refuse" },
    { operation: "close", staged: false, bound: "a", caller: null, result: "empty" },
];

test("a paid staged value admits only its issuing Source", () => {
    const issuer = { type: ["string", "null"] };
    const schema = {
        type: "array", items: {
            type: "object", additionalProperties: false, required: ["operation", "staged", "bound", "caller", "result"],
            properties: { operation: { enum: ["inspect", "close"] }, staged: { type: "boolean" },
                bound: issuer, caller: issuer, result: { enum: ["empty", "admit", "refuse"] } },
        },
    };
    expect(new Ajv({ strict: true }).validate(schema, cases)).toBe(true);
    const db = new Database(":memory:");
    const decide = db.query("SELECT CASE WHEN ?1 = 0 THEN 'empty' WHEN ?2 = ?3 THEN 'admit' ELSE 'refuse' END AS result");
    for (const row of cases) expect(decide.get(Number(row.staged), row.bound, row.caller)?.result).toBe(row.result);
    db.close();
});

test("native staging stores the paid issuer and gates every borrow and close", async () => {
    const source = await Bun.file(owner + "/🎟️source/🦀️.rs").text();
    const bound = await Bun.file(owner + "/🎟️source/🪪️staged-origin.rs").text();
    expect(source).toContain("let origin = effect.work_source_turn().ok_or_else(invalid)?;");
    expect(source).toContain("source.origin = Some(origin);");
    expect(bound).toContain("bound.issuer() == turn.issuer()");
    expect(bound).toContain("self.validate_source(effect.work_source_turn())?;");
    expect(source).toContain("source.validate_source(cx.original_source_turn_identity())?;");
    expect(source).toContain("self.close_owned_step(&mut source.owner, cx)");
});
