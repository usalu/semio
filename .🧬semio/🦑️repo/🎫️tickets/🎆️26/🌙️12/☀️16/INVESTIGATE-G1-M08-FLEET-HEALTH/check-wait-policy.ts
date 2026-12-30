import Ajv from "ajv";
import {parse} from "@babel/parser";
const {schema,policy,test}=JSON.parse(await Bun.stdin.text());
const validate=new Ajv({strict:false}).compile(schema);
if(!validate(policy))throw Error(JSON.stringify(validate.errors));
for(const bad of [{followerMaximumMilliseconds:60001},{currentMaximumMilliseconds:1800001},{followerMaximumMilliseconds:999},{waitMaximumMilliseconds:90000}])if(validate({...policy,lock:{...policy.lock,...bad}}))throw Error("invalid policy accepted");
parse(test,{sourceType:"module",plugins:["typescript","importAttributes"]});
process.stdout.write("policy validates; invalid vectors rejected; test parses\n");
