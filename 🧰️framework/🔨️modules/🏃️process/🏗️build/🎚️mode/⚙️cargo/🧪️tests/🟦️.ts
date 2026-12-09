import{expect,test}from"bun:test";
import Ajv from"ajv";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import profileSchema from"../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json"with{type:"json"};
import{appendCargoProfileConfigurationArgumentsV1}from"../🟦️.ts";

const protocol=schema.definitions.Protocol.const,selector=(index:number)=>`profile.prototype.package."p${index}".opt-level=1`,selectors=(count:number)=>Array.from({length:count},(_,index)=>selector(index)),declared=(count:number)=>Array.from({length:count},(_,index)=>"a"+index);

test("the invocation bound is the declared bound plus one config pair per selector and agrees with the profile policy", () => {
  expect(protocol.maximumInvocationArguments).toBe(protocol.maximumDeclaredArguments + 2 * protocol.maximumSelectors);
  expect(protocol.maximumSelectors).toBe(profileSchema.definitions.PolicyProtocol.const.maximumSelectors);
  expect(profileSchema.definitions.PolicyProtocol.const.maximumSelectorBytes).toBe(protocol.maximumArgumentBytes);
  expect(schema.definitions.Selectors.maxItems).toBe(protocol.maximumSelectors);
  expect(schema.definitions.Arguments.maxItems).toBe(protocol.maximumDeclaredArguments);
  expect(schema.definitions.Invocation.maxItems).toBe(protocol.maximumInvocationArguments);
});

test("a maximal declared invocation with maximal selectors is admitted and agrees with the independent validator", () => {
  const args = declared(protocol.maximumDeclaredArguments), result = appendCargoProfileConfigurationArgumentsV1(args, "prototype", selectors(protocol.maximumSelectors));
  expect(result).toHaveLength(protocol.maximumInvocationArguments);
  expect(new Ajv({ strict: true }).compile({ ...schema, $ref: "#/definitions/Invocation" })(result)).toBe(true);
  expect(result.slice(args.length)).toEqual(selectors(protocol.maximumSelectors).flatMap(value => ["--config", value]));
});

test("a wasm component prototype invocation with a typical argument list exceeding five hundred and twelve entries is admitted", () => {
  const result = appendCargoProfileConfigurationArgumentsV1(["build", "--locked", "--offline", "--profile", "prototype", "--target", "wasm32-wasip2", "--", "--flag"], "prototype", selectors(241));
  expect(result).toHaveLength(9 + 482);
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
