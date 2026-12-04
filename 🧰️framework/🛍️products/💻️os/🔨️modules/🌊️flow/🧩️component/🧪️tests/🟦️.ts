import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {parse} from "@iarna/toml";
import fixture from "./🔣️.json" with {type:"json"};

test("the browser component links its exported bridge directly and keeps browser entropy",()=>{
 const text=readFileSync(new URL("../📦️packages/🦀️rust/Cargo.toml",import.meta.url),"utf8"),native=Bun.TOML.parse(text) as any,independent=parse(text) as any;
 expect(native).toEqual(independent);expect(native.package.name).toBe(fixture.component);expect(native.lib["crate-type"]).toEqual(["cdylib"]);
 expect(native.dependencies).toEqual({[fixture.bridge]:{path:fixture.bridgePath}});
 expect(native.target["cfg(all(target_arch = \"wasm32\", not(target_env = \"p2\")))"].dependencies.getrandom.features).toContain(fixture.browserEntropyFeature);
 expect(readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8")).toContain("extern crate semio_os_flow_wasm as _;");
 const bridge=readFileSync(new URL("../../🕸️wasm/🦀️.rs",import.meta.url),"utf8"),exports=readFileSync(new URL("../../🕸️wasm/🔗️linear-memory/🦀️.rs",import.meta.url),"utf8");
 expect(bridge).toContain("mod linear_memory;");for(const name of fixture.browserExports)expect(exports).toContain(`fn ${name}(`);
});
