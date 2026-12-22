import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import fixture from "./🔣️.json" with {type:"json"};
test("glTF artifact links its authored format provider",()=>{
 const base=new URL("../../",import.meta.url),file=new URL("📦️packages/🦀️rust/Cargo.toml",base),doc=Bun.TOML.parse(readFileSync(file,"utf8")) as any,dependency=doc.dependencies[fixture.dependency];
 expect(doc.package.name).toBe(fixture.package);expect(dependency?.path).toBe(fixture.relative);
 const provider=Bun.TOML.parse(readFileSync(resolve(fileURLToPath(file),"..",dependency.path,"Cargo.toml"),"utf8")) as any;
 expect(provider.package.name).toBe(fixture.dependency);
});
