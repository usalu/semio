/** 🧵️ Contract: a plain `cargo` run that adds the front-end bound of the admission module (`../../🧵️plain-cargo/⚙️.toml`) ends the rustflags of every wasm target of the workspace with one `-Z threads=N`, `1 <= N <= 4`, and keeps every authored flag before it (the link arguments of a component stay). The merge is read by `cargo` itself as the independent oracle.
 * @see ../🧵️frontend-threads/🟦️.ts */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {parse as parseToml} from "smol-toml";
import {hermeticRustV1} from "../../../../../🧪️testing/🧰️toolchain/🧼️hermetic/🟦️.ts";

const bound=fileURLToPath(new URL("../../🧵️plain-cargo/⚙️.toml",import.meta.url)),root=fileURLToPath(new URL("../../../../../../../../",import.meta.url)),authored=parseToml(readFileSync(`${root}.cargo/config.toml`,"utf8")) as any,extra=parseToml(readFileSync(bound,"utf8")) as any;
const threads=(flags:readonly string[]):number[]=>flags.flatMap((flag,index)=>flag==="-Z"&&/^threads=\d+$/u.test(flags[index+1]??"")?[Number(flags[index+1]!.slice(8))]:[]);

test("the bound ends the rustflags of every wasm target with one admitted-sized thread count",()=>{
 for(const target of ["wasm32-wasip2","wasm32-unknown-unknown"]){
  const merged=[...authored.target[target].rustflags as string[],...extra.target[target].rustflags as string[]],counts=threads(merged);
  expect(counts[0],`${target} authors the every-core count`).toBe(0);
  expect(counts.at(-1)!).toBeGreaterThanOrEqual(1);
  expect(counts.at(-1)!).toBeLessThanOrEqual(4);
  expect(merged.slice(0,authored.target[target].rustflags.length)).toEqual(authored.target[target].rustflags);
 }
 expect(threads([...authored.build.rustflags as string[],...extra.build.rustflags as string[]]).at(-1)).toBe(threads(extra.build.rustflags).at(-1));
});

test("cargo merges the bound after the authored flags",()=>{
 const rust=hermeticRustV1(),run=spawnSync(rust.cargo,["-Zunstable-options","config","get","target.wasm32-wasip2.rustflags","--format","json","--config",bound],{cwd:root,encoding:"utf8",env:rust.environment});
 expect(run.error,"cargo starts on the pinned toolchain").toBeUndefined();expect(run.status,run.stderr).toBe(0);
 const flags=JSON.parse(run.stdout).target["wasm32-wasip2"].rustflags as string[];
 expect(threads(flags)).toEqual([0,...threads(extra.target["wasm32-wasip2"].rustflags)]);
 expect(flags.filter(flag=>flag.startsWith("link-arg="))).toEqual((authored.target["wasm32-wasip2"].rustflags as string[]).filter(flag=>flag.startsWith("link-arg=")));
});

test("an agent that unsets RUSTC_WRAPPER still gets the admission scheduler, a deliberate empty wrapper stays plain, and the authored rustflags are untouched (no fingerprint change)",async()=>{
 const {repositoryCompilerWrapperV1}=await import(`${root}🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/🟦️.ts`);
 expect(repositoryCompilerWrapperV1({})).toBe("repo");
 expect(repositoryCompilerWrapperV1({RUSTC_WRAPPER:undefined})).toBe("repo");
 expect(repositoryCompilerWrapperV1({RUSTC_WRAPPER:""})).toBe("");
 expect(repositoryCompilerWrapperV1({RUSTC_WRAPPER:"sccache"})).toBe("sccache");
 expect(authored.build["rustc-wrapper"],"the wrapper of the environment equals the authored one, so nothing is fingerprinted anew").toBe("repo");
 expect(threads(authored.build.rustflags)).toEqual([0]);
});
