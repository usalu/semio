import {test,expect} from "bun:test";
import {join} from "node:path";
import * as host from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts";
import * as component from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts";
import {loadRootCommandOwnerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🟦️.ts";
test("the live scheduler consumers load",()=>{expect(Object.keys(host).length).toBeGreaterThan(0);expect(Object.keys(component).length).toBeGreaterThan(0);});
test("the public Hub command resolves its real lazy owner",async()=>{
 const {Owner,packageRoot}=await loadRootCommandOwnerV1(process.cwd(),"dev",["hub"]);
 expect(typeof Owner).toBe("function");
 expect(packageRoot).toBe(join(process.cwd(),"🌎️hub","📦️packages","🦀️rust"));
});
