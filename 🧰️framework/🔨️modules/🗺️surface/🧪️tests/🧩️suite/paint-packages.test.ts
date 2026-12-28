import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {parse as parseToml} from "@iarna/toml";
import fixture from "./paint-packages.json";

test("surface test routes name real package owners",async()=>{
 const root=resolve(import.meta.dir,"../.."),script=readFileSync(join(root,"📦️packages/🦀️rust/📜️script.ts"),"utf8"),match=/const SURFACE_PACKAGES = (\[[^\n]+\]);/u.exec(script);
 expect(match).not.toBeNull();
 const routes=JSON.parse(match![1]!) as string[],packages=new Set<string>();
 const paintSource=readFileSync(join(root,"🎨️paint/📦️packages/🦀️rust/Cargo.toml"),"utf8"),paint=Bun.TOML.parse(paintSource) as {dependencies:Record<string,unknown>;"dev-dependencies":Record<string,unknown>};expect(paint).toEqual(parseToml(paintSource));
 for await(const path of new Bun.Glob("**/Cargo.toml").scan({cwd:root,onlyFiles:true})){const manifest=Bun.TOML.parse(readFileSync(join(root,path),"utf8")) as {package?:{name?:string}};if(manifest.package?.name)packages.add(manifest.package.name);}
 for(const name of routes)expect(packages.has(name),name).toBe(true);
 for(const name of fixture.required)expect(packages.has(name),name).toBe(true);
 for(const name of fixture.absent){expect(routes).not.toContain(name);expect(paint.dependencies).not.toHaveProperty(name);expect(paint["dev-dependencies"]).not.toHaveProperty(name);}
});
