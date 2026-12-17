import {expect,test} from "bun:test";
import fixture from "./unit-local-closure.json" with {type:"json"};
import {unitCacheModeV1,unitCacheChainEnvironmentV1,unitCacheWrapperRefusalV1,UNIT_CACHE_SCRIPT_V1,UNIT_CACHE_LOCAL_SCRIPT_V1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
test("unit cache chooses a distinct local closure only for explicit remote off",async()=>{expect(unitCacheModeV1({SEMIO_UNIT_CACHE_REMOTE:fixture.off})).toBe(fixture.local);expect(unitCacheModeV1({})).toBe(fixture.fleet);const local=await import(UNIT_CACHE_LOCAL_SCRIPT_V1);expect(typeof local.wrapRustcV1).toBe("function");});

test("local mode survives the compiler environment block",()=>{const env=unitCacheChainEnvironmentV1({wrapper:"w",cacheRoot:"c",lane:"l",laneRoot:"r",inner:["rustc"],focus:[],slots:1,environment:{SEMIO_UNIT_CACHE_REMOTE:fixture.off}});expect(env.SEMIO_UNIT_CACHE_REMOTE).toBe(fixture.off);});

test("explicit off rejects inherited fleet endpoint and token",async()=>{const {readFleetSettingsV1}=await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📡️client/🟦️.ts");expect(readFleetSettingsV1(process.cwd(),{SEMIO_UNIT_CACHE_REMOTE:fixture.off,SEMIO_REMOTE_CACHE_ENDPOINT:"http://127.0.0.1:9",SEMIO_REMOTE_CACHE_TOKEN:"unused-test-token"})).toBeUndefined();});

test("enabled fleet keeps its distinct full entry and does not fall back to local",async()=>{expect(unitCacheModeV1({SEMIO_UNIT_CACHE_REMOTE:"on"})).toBe(fixture.fleet);expect(UNIT_CACHE_SCRIPT_V1).not.toBe(UNIT_CACHE_LOCAL_SCRIPT_V1);});

test("wrapper refusal renders the failure in both languages",()=>{const text=unitCacheWrapperRefusalV1("fixture-fault");expect(text).toContain("fixture-fault");expect(text).toContain("\n[repo cargo]");});
