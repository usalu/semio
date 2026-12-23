/** 🎛️ The `components describe` argument law: the facet defaults to `model`, `--facet model|browser` composes with `--profile` in either order and with `--all`,
 * and an unknown or missing facet value is the usage error. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { isAbsolute, resolve } from "node:path";
import { parseArgs } from "node:util";
import schema from "../../🧩️component-stage/🧬️schema/🔣️arguments.json" with {type:"json"};
import cases from "./snapshot-cases.json" with {type:"json"};
import laneCases from "./lane-cases.json" with {type:"json"};
import sourceCases from "./source-cases.json" with {type:"json"};
import { componentProfileV1 } from "../../🏷️component-receipt/🟦️.ts";
import { componentsDescribeArgumentsV1 } from "../../🧩️component-stage/🟦️.ts";
import { buildModeEnvironment, buildModePolicy, readBuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";

import {
  createScriptProcessEnvelope, receiveScriptProcessInvocation, requireIssuedResourceControlInvocationV1,
  scriptInvocationEnvironment, withIssuedResourceControlV1, withScriptProcessEnvelope,
  SCRIPT_PROCESS_INVOCATION_ENV,
} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";

const USAGE = /usage: components describe/u;
process.env.SEMIO_BUILD_MODE ??= "prototype";
const defaultProfile = componentProfileV1(buildModePolicy(readBuildMode(process.env.SEMIO_BUILD_MODE)).cargoProfile);

test("🧩 the default facet is model", () => {
  const parsed = componentsDescribeArgumentsV1(["alpha", "beta-two"]);
  expect(parsed).toEqual({ all: false, pluginIds: ["alpha", "beta-two"], profile: defaultProfile, facet: "model" });
});

test("🎚️ the admitted build mode chooses the default profile without the environment", () => {
  const ambient = process.env.SEMIO_BUILD_MODE;
  delete process.env.SEMIO_BUILD_MODE;
  try {
    expect(() => componentsDescribeArgumentsV1(["alpha"])).toThrow("Build mode must be prototype or release");
    for (const mode of ["prototype", "release"] as const) expect(componentsDescribeArgumentsV1(["alpha"], mode).profile).toBe(componentProfileV1(buildModePolicy(mode).cargoProfile));
  } finally {
    process.env.SEMIO_BUILD_MODE = ambient;
  }
});

test("🌐 --facet browser keeps the plugin ids", () => {
  expect(componentsDescribeArgumentsV1(["alpha", "--facet", "browser", "beta-two"])).toEqual({ all: false, pluginIds: ["alpha", "beta-two"], profile: defaultProfile, facet: "browser" });
  expect(componentsDescribeArgumentsV1(["--facet", "browser", "alpha"]).facet).toBe("browser");
});

test("🎚️ --facet combines with --profile release in either order", () => {
  const expected = { all: false, pluginIds: ["alpha"], profile: "release", facet: "browser" };
  expect(componentsDescribeArgumentsV1(["--profile", "release", "--facet", "browser", "alpha"])).toEqual(expected);
  expect(componentsDescribeArgumentsV1(["--facet", "browser", "--profile", "release", "alpha"])).toEqual(expected);
});

test("🗂️ --all --facet browser selects every component in the browser facet", () => {
  expect(componentsDescribeArgumentsV1(["--all", "--facet", "browser"])).toEqual({ all: true, pluginIds: [], profile: defaultProfile, facet: "browser" });
  expect(componentsDescribeArgumentsV1(["--facet", "model", "--all"])).toEqual({ all: true, pluginIds: [], profile: defaultProfile, facet: "model" });
});

test("🚫 an invalid facet value is the usage error", () => {
  expect(() => componentsDescribeArgumentsV1(["alpha", "--facet", "js"])).toThrow(USAGE);
  expect(() => componentsDescribeArgumentsV1(["alpha", "--facet", "Browser"])).toThrow(USAGE);
});

test("🚫 a --facet without a value is the usage error", () => {
  expect(() => componentsDescribeArgumentsV1(["alpha", "--facet"])).toThrow(USAGE);
  expect(() => componentsDescribeArgumentsV1(["--facet"])).toThrow(USAGE);
  expect(() => componentsDescribeArgumentsV1(["--profile", "release", "alpha", "--facet"])).toThrow(USAGE);
});

test("compiler admission receives the component invocation from a profile-only environment", async () => {
  const profile = buildModeEnvironment("prototype", {});
  expect(profile[SCRIPT_PROCESS_INVOCATION_ENV]).toBeUndefined();
  const envelope = createScriptProcessEnvelope(
    { version: 1, owner: "test:component-compiler", maximumElapsedMilliseconds: 10000 }, {}, Date.now(),
  );
  await withScriptProcessEnvelope(envelope, original =>
    withIssuedResourceControlV1(original, "test:component-compiler", 1000, async phase => {
      const environment = scriptInvocationEnvironment(original, profile);
      await receiveScriptProcessInvocation(environment, async received => {
        expect(received).toBe(original);
        requireIssuedResourceControlInvocationV1(phase, received);
        expect(() => requireIssuedResourceControlInvocationV1({ ...phase }, received)).toThrow("Live Original resource control issuance required");
      });
      expect(profile[SCRIPT_PROCESS_INVOCATION_ENV]).toBeUndefined();
    }));
});

test("managed snapshot selection accepts one absolute host path",()=>{
 const validate=new Ajv({strict:true}).compile(schema),absolute=resolve("snapshot-fixture");
 for(const row of cases){
  const args=row.args.map(value=>value==="<absolute>"?absolute:value);
  let independent=false;
  try{const parsed=parseArgs({args,allowPositionals:true,strict:true,tokens:true,options:{"snapshot-root":{type:"string"},all:{type:"boolean"},facet:{type:"string"},profile:{type:"string"}}});independent=parsed.tokens.filter(token=>token.kind==="option"&&token.name==="snapshot-root").length===1&&typeof parsed.values["snapshot-root"]==="string"&&isAbsolute(parsed.values["snapshot-root"]);}catch{}
  expect(independent).toBe(row.accepted);
  if(row.accepted){const result=componentsDescribeArgumentsV1(args);expect(result.snapshotRoot).toBe(absolute);expect(validate(result)).toBe(true);}else expect(()=>componentsDescribeArgumentsV1(args)).toThrow();
 }
});

test("the compiler lane minimum accepts one bounded decimal byte count",()=>{
 const ajv=new Ajv({strict:true}),validate=ajv.compile(schema),validateAmount=ajv.compile(schema.properties.minimumLaneFreeBytes);
 for(const {tail,accepted} of laneCases){
  const args=["alpha","--facet","browser",...tail];
  let independent:number|null=null;
  try{
   const parsed=parseArgs({args,allowPositionals:true,strict:true,tokens:true,options:{"minimum-lane-free":{type:"string"},facet:{type:"string"}}});
   const amount=parsed.values["minimum-lane-free"];
   if(typeof amount==="string"&&/^[1-9][0-9]*$/u.test(amount)&&validateAmount(Number(amount))&&parsed.tokens.filter(token=>token.kind==="option"&&token.name==="minimum-lane-free").length===1)independent=Number(amount);
  }catch{}
  expect(independent).toBe(accepted);
  if(accepted===null)expect(()=>componentsDescribeArgumentsV1(args)).toThrow(USAGE);
  else {
   const result=componentsDescribeArgumentsV1(args);
   expect(result.minimumLaneFreeBytes).toBe(accepted);
   expect(validate(result)).toBe(true);
  }
 }
});


test("describe source capture and retained roots are mutually exclusive",()=>{
 const validate=new Ajv({strict:true}).compile(schema),absolute=resolve("snapshot-fixture");
 for(const row of sourceCases){const args=row.args.map(value=>value==="<absolute>"?absolute:value);let oracle="invalid";
  try{const parsed=parseArgs({args,allowPositionals:true,strict:true,tokens:true,options:{"snapshot-sources":{type:"boolean"},"snapshot-root":{type:"string"},facet:{type:"string"},profile:{type:"string"},all:{type:"boolean"}}}),flags=parsed.tokens.filter(token=>token.kind==="option"&&(token.name==="snapshot-root"||token.name==="snapshot-sources"));if(flags.length<=1&&(parsed.values["snapshot-root"]===undefined||isAbsolute(parsed.values["snapshot-root"] as string)))oracle=parsed.values["snapshot-sources"]?"capture":parsed.values["snapshot-root"]?"retained":"none";}catch{}
  expect(oracle,row.args.join(" ")).toBe(row.source);if(row.source==="invalid")expect(()=>componentsDescribeArgumentsV1(args)).toThrow(USAGE);else{const actual=componentsDescribeArgumentsV1(args);expect(actual.snapshotSources===true?"capture":actual.snapshotRoot?"retained":"none").toBe(row.source);expect(validate(actual)).toBe(true);}
 }
 expect(validate({all:false,pluginIds:["alpha"],profile:"prototype",facet:"model",snapshotSources:true,snapshotRoot:absolute})).toBe(false);
});

test("published emitter selection is exact and prototype only", async () => {
 const {default: rows}=await import("./emitter-cases.json", {with:{type:"json"}});
 const {Database}=await import("bun:sqlite");
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),pin=["a".repeat(64),"b".repeat(64),"c".repeat(64)].join(":");
 db.run("create table cases(accepted integer)");
 for(const row of rows){
  const args=row.args.map(value=>value==="<pin>"?pin:value);
  let independent=false;
  try {const parsed=parseArgs({args,allowPositionals:true,strict:true,tokens:true,options:{"published-emitter":{type:"string"},profile:{type:"string"},all:{type:"boolean"}}});const values=parsed.values;independent=parsed.tokens.filter(token=>token.kind==="option"&&token.name==="published-emitter").length===1&&values.profile!=="release"&&typeof values["published-emitter"]==="string"&&/^[0-9a-f]{64}(?::[0-9a-f]{64}){2}$/u.test(values["published-emitter"]);}catch{}
  db.run("insert into cases values(?)",[independent?1:0]);expect(independent).toBe(row.accepted);
  if(row.accepted){const actual=componentsDescribeArgumentsV1(args);expect(actual.publishedEmitter).toBe(pin);expect(validate(actual)).toBe(true);}else expect(()=>componentsDescribeArgumentsV1(args)).toThrow();
 }
 expect(db.query("select sum(accepted) count from cases").get()).toEqual({count:2});db.close();
});
