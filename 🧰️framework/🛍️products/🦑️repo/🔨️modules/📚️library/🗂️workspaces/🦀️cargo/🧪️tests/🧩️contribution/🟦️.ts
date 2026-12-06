import {expect, test} from "bun:test";
import Ajv from "ajv";
import {parseCargoWorkspaceContribution} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "../🧫️fixtures/🔣️.json" with {type:"json"};

const validate = new Ajv({strict:true, allErrors:true}).compile(schema);
test("portable admitted workspace contributions match independent JSON schema", () => {
    for (const value of fixture.accepted) {
        expect(validate(value)).toBe(true);
        expect<unknown>(parseCargoWorkspaceContribution(value)).toEqual(value);
    }
    for (const row of fixture.rejected) {
        expect(validate(row.value)).toBe(false);
        const parse = () => parseCargoWorkspaceContribution(row.value);
        if ("diagnostic" in row) expect(parse).toThrow(row.diagnostic);
        else expect(parse).toThrow();
    }
});
