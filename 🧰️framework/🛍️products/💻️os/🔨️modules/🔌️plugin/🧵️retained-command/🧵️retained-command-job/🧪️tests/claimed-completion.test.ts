import { expect, test } from "bun:test";
import Ajv from "ajv";
import rows from "./claimed-completion.json";

test("claimed completion vectors are closed and match the independent decision", () => {
 const validate = new Ajv().compile({type:"array",items:{type:"object",additionalProperties:false,required:["opted","published","ordinaryComplete","decision"],properties:{opted:{type:"boolean"},published:{type:"boolean"},ordinaryComplete:{type:"boolean"},decision:{enum:["ordinary","complete","continue"]}}}});
 expect(validate(rows),JSON.stringify(validate.errors)).toBe(true);
 for (const row of rows) expect(row.decision).toBe(!row.opted || row.ordinaryComplete ? "ordinary" : row.published ? "complete" : "continue");
});
