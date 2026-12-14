import {validateJsonSchemaSubset} from "../../../../../🧬️schema/✅️validator/🟦️.ts";
import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixtures from "./🔣️.json" with {type:"json"};
import {parseWitnessExchangeV1} from "../🟦️.ts";
test("closed offer and answer share a neutral independently validated contract",()=>{const oracle=new Ajv({strict:false}).compile(schema);for(const row of fixtures){expect(oracle(row)).toBe(true);expect(validateJsonSchemaSubset(schema,row)).toEqual([]);expect(parseWitnessExchangeV1(row)).toEqual(row);}for(const row of [{...fixtures[0],accepted:true},{...fixtures[1],offerId:0},{...fixtures[0],bytes:new Array(4097).fill(0)},{...fixtures[1],extra:true}]){expect(oracle(row)).toBe(false);expect(validateJsonSchemaSubset(schema,row).length).toBeGreaterThan(0);expect(()=>parseWitnessExchangeV1(row)).toThrow();}expect(()=>parseWitnessExchangeV1({...fixtures[1],owner:{...fixtures[1].owner,activationGeneration:"0"}})).toThrow();expect(()=>parseWitnessExchangeV1({...fixtures[1],owner:{...fixtures[1].owner,kind:"foreign"}})).toThrow();});
