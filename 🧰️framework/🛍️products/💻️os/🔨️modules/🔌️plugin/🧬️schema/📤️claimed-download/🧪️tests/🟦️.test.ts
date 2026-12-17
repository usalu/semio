import { expect, test } from "bun:test";
import Ajv from "ajv";
import schema from "../🔣️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import queueFixture from "../../../📜️declaration/🎞️media/📤️producer/🧪️tests/📥️custody/🔣️.json" with { type: "json" };
test("mounted download request and receipt fixture matches its owned schema", () => {
 const validate=new Ajv({ strict: true }).compile(schema);
 expect(validate(fixture)).toBe(true);
 expect(validate({ ...fixture, source: { ...fixture.source, operation: "0" } })).toBe(false);
 expect(validate({ ...fixture, source: { ...fixture.source, generation: "0" } })).toBe(true);
 expect(fixture.turns.map(turn => [turn.action,turn.result])).toEqual([["read","page"],["acknowledge","accepted"],["read","end"],["close","closed"]]);
 expect(fixture.handle.encoding).toBe("semio-claimed-handle-v1");
 expect(fixture.turns[0]!.bytes.length).toBeLessThanOrEqual(fixture.handle.maximumBytes);
 expect(fixture.turns[1]!.length).toBe(fixture.turns[0]!.bytes.length);
 expect(BigInt(fixture.turns[2]!.offset)).toBe(BigInt(fixture.turns[0]!.offset)+BigInt(fixture.turns[1]!.length));
});

test("queue alias cases satisfy the independent schema", () => {
 const schema={type:"object",additionalProperties:false,required:["strongAlias","weakAlias","exclusive"],properties:{strongAlias:{const:"refuse"},weakAlias:{const:"refuse"},exclusive:{const:"allow"}}};
 expect(new Ajv({strict:true}).validate(schema,queueFixture.claimedBorrow)).toBe(true);
});
