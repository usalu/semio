import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {parse} from "smol-toml";
test("kernel has exactly its declared physical workspace",()=>{
 const member="🧰️framework/🔨️modules/🎠️kernel/📦️packages/🦀️rust",read=(path:string)=>parse(readFileSync(path,"utf8")) as any,root=read("Cargo.toml"),framework=read("🧰️framework/Cargo.toml"),pkg=read(member+"/Cargo.toml");
 expect(resolve(dirname(member+"/Cargo.toml"),pkg.package.workspace)).toBe(resolve("🧰️framework"));expect(framework.workspace.members).toContain(member.replace("🧰️framework/",""));expect(root.workspace.members).not.toContain(member);
});

test("pixels companion has exactly its declared physical workspace",()=>{
 const member="🧰️framework/🔨️modules/🔲️pixels/🧪️tests/🥣️companion/📦️packages/🦀️rust",read=(path:string)=>parse(readFileSync(path,"utf8")) as any,root=read("Cargo.toml"),framework=read("🧰️framework/Cargo.toml"),pkg=read(member+"/Cargo.toml");
 expect(resolve(dirname(member+"/Cargo.toml"),pkg.package.workspace)).toBe(resolve("🧰️framework"));expect(framework.workspace.members).toContain(member.replace("🧰️framework/",""));expect(root.workspace.members).not.toContain(member);
});
