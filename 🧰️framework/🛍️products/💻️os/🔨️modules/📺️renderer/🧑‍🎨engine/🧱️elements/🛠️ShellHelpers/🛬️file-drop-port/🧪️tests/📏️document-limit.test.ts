import {test,expect} from "bun:test";
import Ajv from "ajv";
import fixture from "./🧬️document-limit.json";
import {droppedDocumentSetLimitV1} from "../🟦️.ts";
test("document set limit follows the selected declared action",()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["action","commands","expected"],properties:{action:{type:"string"},commands:{type:"array"},expected:{anyOf:[{type:"integer"},{type:"null"}]}},additionalProperties:false}}},additionalProperties:false};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 for(const row of fixture.cases){expect(droppedDocumentSetLimitV1({commands:row.commands} as never,row.action)??null).toBe(row.expected);expect(droppedDocumentSetLimitV1({modes:[{commands:row.commands}]} as never,row.action)??null).toBe(row.expected);}
});
