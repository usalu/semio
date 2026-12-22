import{expect,test}from"bun:test";
import Ajv from"ajv";
import {Database} from "bun:sqlite";
import counts from "./selector-count.json";
import vectors from "./selector-arguments.json";
import TOML from "@iarna/toml";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import profileSchema from"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json"with{type:"json"};
import{appendCargoProfileConfigurationArgumentsV1}from"../🟦️.ts";

const protocol=schema.definitions.Protocol.const,selector=(index:number)=>`profile.prototype.package."p${index}".opt-level=1`,selectors=(count:number)=>Array.from({length:count},(_,index)=>selector(index)),declared=(count:number)=>Array.from({length:count},(_,index)=>"a"+index);

test("the invocation bound covers declared arguments and one argument per selector and agrees with the profile policy", () => {
  expect(protocol.maximumInvocationArguments).toBeGreaterThanOrEqual(protocol.maximumDeclaredArguments + protocol.maximumSelectors);
  expect(protocol.maximumSelectors).toBe(profileSchema.definitions.PolicyProtocol.const.maximumSelectors);
  expect(profileSchema.definitions.PolicyProtocol.const.maximumSelectorBytes).toBe(protocol.maximumArgumentBytes);
  expect(schema.definitions.Selectors.maxItems).toBe(protocol.maximumSelectors);
  expect(schema.definitions.Arguments.maxItems).toBe(protocol.maximumDeclaredArguments);
  expect(schema.definitions.Invocation.maxItems).toBe(protocol.maximumInvocationArguments);
});

test("a maximal declared invocation with maximal selectors is admitted and agrees with the independent validator", () => {
  const args = declared(protocol.maximumDeclaredArguments), result = appendCargoProfileConfigurationArgumentsV1(args, "prototype", selectors(protocol.maximumSelectors));
  expect(result).toHaveLength(protocol.maximumDeclaredArguments + protocol.maximumSelectors);
  expect(new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/Invocation" })(result)).toBe(true);
  expect(result.slice(args.length)).toEqual(selectors(protocol.maximumSelectors).map(value => "--config=" + value));
});

test("a wasm component prototype invocation with a typical argument list exceeding five hundred and twelve entries is admitted", () => {
  const result = appendCargoProfileConfigurationArgumentsV1(["build", "--locked", "--offline", "--profile", "prototype", "--target", "wasm32-wasip2", "--", "--flag"], "prototype", selectors(258));
  expect(result).toHaveLength(9 + 258);
  expect(result.indexOf("--")).toBe(result.length - 2);
});

test("every exceeded bound names itself and its observed size in English and German", () => {
  const long = "profile.prototype.x=\"" + "x".repeat(protocol.maximumArgumentBytes) + "\"";
  for (const [call, english, german] of [
    [() => appendCargoProfileConfigurationArgumentsV1(declared(protocol.maximumDeclaredArguments + 1), "prototype", []), `declared arguments ${protocol.maximumDeclaredArguments + 1} exceed the bound ${protocol.maximumDeclaredArguments}`, `deklarierte Argumente ${protocol.maximumDeclaredArguments + 1} überschreiten die Grenze ${protocol.maximumDeclaredArguments}`],
    [() => appendCargoProfileConfigurationArgumentsV1([], "prototype", selectors(protocol.maximumSelectors + 1)), `selectors ${protocol.maximumSelectors + 1} exceed the bound ${protocol.maximumSelectors}`, `Selektoren ${protocol.maximumSelectors + 1} überschreiten die Grenze ${protocol.maximumSelectors}`],
    [() => appendCargoProfileConfigurationArgumentsV1([], "prototype", [long]), `bytes per argument ${long.length} exceed the bound ${protocol.maximumArgumentBytes}`, `Bytes je Argument ${long.length} überschreiten die Grenze ${protocol.maximumArgumentBytes}`],
  ] as const) {
    let message = "";
    try { call(); } catch (reason) { message = String(reason); }
    expect(message).toContain(english);
    expect(message).toContain(german);
  }
});

test("malformed or foreign selector data stays refused", () => {
  expect(() => appendCargoProfileConfigurationArgumentsV1([], "prototype", ["profile.release.lto=\"off\""])).toThrow("exact-finite-cargo-profile-selector-data-required");
  expect(() => appendCargoProfileConfigurationArgumentsV1(["a\0"], "prototype", [])).toThrow("exact-finite-cargo-profile-selector-data-required");
  expect(() => appendCargoProfileConfigurationArgumentsV1([], "prototype", [selector(1), selector(1)])).toThrow("exact-finite-cargo-profile-selector-data-required");
});


test("neutral selector count vectors match the independent SQLite and Ajv bounds",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/Selectors"});
 try{for(const row of counts){const input=selectors(row.count),oracle=db.query("SELECT ?1 BETWEEN 0 AND 512 AS accepted").get(row.count) as {accepted:number};expect(Boolean(oracle.accepted)).toBe(row.accepted);expect(validate(input)).toBe(row.accepted);if(row.accepted)expect(appendCargoProfileConfigurationArgumentsV1([],"prototype",input)).toHaveLength(row.count);else expect(()=>appendCargoProfileConfigurationArgumentsV1([],"prototype",input)).toThrow();}}finally{db.close();}
});


test("neutral compact selectors preserve exact Cargo arguments and TOML meaning",()=>{
 for(const row of vectors){const result=appendCargoProfileConfigurationArgumentsV1(row.args,"prototype",row.selectors);expect(result).toEqual(row.expected);for(const selector of row.selectors){const argument=result.find(value=>value==="--config="+selector);expect(argument).toBeDefined();expect(TOML.parse(argument!.slice(9))).toEqual(Bun.TOML.parse(selector));}}
});

test("the compact prefix counts toward the UTF-8 argument bound",()=>{
 const prefix='profile.prototype.x="',suffix='"',limit=protocol.maximumArgumentBytes-Buffer.byteLength("--config="+prefix+suffix);
 const valid=prefix+"x".repeat(limit)+suffix;expect(Buffer.byteLength(appendCargoProfileConfigurationArgumentsV1([],"prototype",[valid])[0]!)).toBe(protocol.maximumArgumentBytes);
 expect(()=>appendCargoProfileConfigurationArgumentsV1([],"prototype",[prefix+"x".repeat(limit+1)+suffix])).toThrow("bytes per argument");
});
