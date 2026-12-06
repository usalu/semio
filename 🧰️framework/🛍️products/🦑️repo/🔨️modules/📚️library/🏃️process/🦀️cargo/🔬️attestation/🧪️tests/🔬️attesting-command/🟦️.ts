import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Command} from "commander";
import {cargoAttestingCommandV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔎️attesting-command.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const formats=(command:readonly string[]):string[]=>{
 const end=command.indexOf("--"),program=new Command().exitOverride().allowUnknownOption().allowExcessArguments().option("--message-format <format...>");
 program.parse([...(end<0?command:command.slice(0,end))],{from:"user"});return program.opts().messageFormat??[];
};

test("a command whose generated Rust Source awaits the compiler is made observable, agreeing with commander and Ajv",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 for(const row of fixture.cases){
  if("refused" in row){expect(()=>cargoAttestingCommandV1(row.command),row.name).toThrow(row.refused);continue;}
  const selected=cargoAttestingCommandV1(row.command);
  expect([...selected],row.name).toEqual(row.expected);
  expect(formats(selected).some(format=>format.startsWith("json")),row.name).toBe(true);
 }
});
