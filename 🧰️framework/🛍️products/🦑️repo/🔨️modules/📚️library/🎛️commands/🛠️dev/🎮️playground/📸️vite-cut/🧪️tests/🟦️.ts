import { expect, test } from "bun:test";
import Ajv from "ajv";
import cases from "./🔣️.json";
import { sourceCutViteRequestAdmittedV1 } from "../🟦️.ts";

test("the cut channel accepts only the finite authenticated request", () => {
  const valid = new Ajv().compile({type:"array",items:{type:"object",required:["name","method","path","secret","status"],properties:{name:{type:"string"},method:{type:"string"},path:{type:"string"},secret:{enum:["correct","wrong"]},status:{enum:[200,403]}}}}); expect(valid(cases)).toBe(true);
  const secret="a".repeat(64); for(const row of cases) expect(sourceCutViteRequestAdmittedV1(row.method,row.path,row.secret==="correct"?secret:"b".repeat(64),secret)?200:403).toBe(row.status);
});
