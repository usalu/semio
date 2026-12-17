import assert from "node:assert/strict";
const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts";
const before=await Bun.file(path).text(),once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};let after=before;
const old='String(playground.ports.wgpu)';assert.equal(after.split(old).length,3);after=after.replaceAll(old,'String(process.env.S_OS_PORT ?? playground.ports.wgpu)');
const native='await runRunScript({ root: join(workspace, WGPU_RENDERER, "⌨️native-entrypoint"), repoRoot: workspace, invocation }, [variant, mode]);';assert.equal(after.split(native).length,3);after=after.replaceAll(native,'await runRunScript({ root: join(workspace, WGPU_RENDERER, "⌨️native-entrypoint"), repoRoot: workspace, invocation }, [variant, mode, ...(process.env.PLAYGROUND_LOCKED_EXAMPLE_ID ? ["--example", process.env.PLAYGROUND_LOCKED_EXAMPLE_ID] : [])]);');
new Bun.Transpiler({loader:"ts"}).transformSync(after);export const plannedEdits=[[path,before,after]];assert(!Bun.argv.includes("--apply"));console.log("Staged dashboard-owned WGPU listener and native example propagation.");
