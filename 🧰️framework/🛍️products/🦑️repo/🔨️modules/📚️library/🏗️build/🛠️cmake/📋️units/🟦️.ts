import {join} from "node:path";
import {captureOwnedCommandV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
import {withResourceLeases} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import {advanceScriptInvocation, createIssuedResourceControlV1, type ScriptInvocation} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {readNativeStorageReservationPolicyV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🟦️.ts";
import {readNativeCallerAuthorityV1} from "../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";
import {withRepositoryToolingStoreV1} from "../../../⚡️caching/💾️storage/🔒️enforcement/🛠️tools/🟦️.ts";
import {provisionNativeToolsV1, withPinnedNativePathV1} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🟦️.ts";
import {ownedNativeToolPortV1} from "../../../⚡️caching/🚀️bootstrap/🛠️tools/🧰️native/🔌️port/🎟️owned/🟦️.ts";
import {toolchainHostV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🧰️toolchains/🟦️.ts";
import {windowsCompilerEnvironment} from "../🪟️toolchain/🟦️.ts";

/** ⚙️ Owns the pinned CMake and Ninja from archive preparation through File API configuration and compiler probing. */
export function withUnitCmakeV1<T>(invocation: ScriptInvocation, body: (tools: Readonly<{cmake:string;ninja:string;run(program:string,args:readonly string[],cwd:string):Promise<string>}>) => Promise<T>): Promise<T> {
  const authority = readNativeCallerAuthorityV1(invocation.capabilities), workspace = authority.repositoryRoot;
  const entry = createIssuedResourceControlV1(invocation, "cache:entry", 0), host = toolchainHostV1();
  return withRepositoryToolingStoreV1(workspace, invocation, entry, async (store, control) => {
    await advanceScriptInvocation(invocation,"units:plan:cpp:toolchain","running");
    const {leaseDirectory} = readNativeStorageReservationPolicyV1(store.storage, store.control);
    const base = {...process.env, ...store.environment}, signal = control.signal, port = ownedNativeToolPortV1(base, control);
    const tools = await withResourceLeases({directory:leaseDirectory, signal, control, resources:[{resource:"native-tools:v1",mode:"exclusive"}]}, () =>
      provisionNativeToolsV1(["cmake", "ninja"],store.root,{...port,log: text => process.stderr.write(text + "\n")},signal,true,host));
    const {environment} = await windowsCompilerEnvironment(workspace, base, control, leaseDirectory);
    const env = withPinnedNativePathV1(environment,host,store.root), suffix = process.platform === "win32" ? ".exe" : "";
    await store.recheck();
    await advanceScriptInvocation(invocation,"units:plan:cpp:configure","running");
    return body({cmake:join(tools.cmake!,`cmake${suffix}`),ninja:join(tools.ninja!,`ninja${suffix}`),run:(program,args,cwd) =>
      captureOwnedCommandV1(program,args,cwd,{control,signal,env,output:authority.transport})});
  });
}
