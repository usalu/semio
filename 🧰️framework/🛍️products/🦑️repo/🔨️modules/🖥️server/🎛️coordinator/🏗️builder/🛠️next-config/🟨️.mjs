import { machinePathV1 } from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {requireNativeStoragePathV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import { createRequire } from "node:module";
import { dirname, relative, resolve } from "node:path";
import { coordinatorBuildPolicy } from "../🎚️mode/🟦️.ts";
import { compilerCapacityWorkerCountV1, scriptCompilerAdmissionControlV1 } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎟️capacity/🟦️.ts";
import { receiveScriptProcessInvocation } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { createNextRebuildAdmissionV1, nextRebuildPluginV1 } from "../🎟️admission/🟦️.ts";
import { readBuildMode } from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🎚️mode/🟦️.ts";
// #region 🧲️Header
// 2025 Ueli Saluz <ueli@semio-tech.com>
// AGPL-3.0
// Next.js configuration for the repo server app, discovered through the literal `next.config.mjs` of the package.
// #endregion 🧲️Header

// #region 🔌️Adapters
// #endregion 🔌️Adapters

const mode = readBuildMode(process.env.SEMIO_BUILD_MODE), policy = coordinatorBuildPolicy(mode, compilerCapacityWorkerCountV1());
const require = createRequire(resolve(import.meta.dirname, "../../📦️packages/🟦️typescript/package.json")), nextRoot = dirname(require.resolve("next/package.json"));
if (require("next/dist/lib/typescript/writeAppTypeDeclarations").semioBoundedTypescriptProjectVersion !== 1) throw Error("The coordinator requires Next with bounded TypeScript declarations");
const rebuild = createNextRebuildAdmissionV1({ directory: machinePathV1(resolve(import.meta.dirname, "../../../../../../../.."), ".cache/b/l/m/data"), environment: process.env, run: work => receiveScriptProcessInvocation(process.env, invocation => work(scriptCompilerAdmissionControlV1(invocation, "next:development-rebuild", 0))) });
const rebuildPlugin = nextRebuildPluginV1(rebuild);
if(!process.env.SEMIO_NEXT_BUILD_DIRECTORY||!process.env.SEMIO_NEXT_TYPESCRIPT_PROJECT)throw Error("Next configuration requires original bounded compiler paths");
const products=machinePathV1(resolve(import.meta.dirname,"../../../../../../../.."),".cache/b/p/m");for(const path of [process.env.SEMIO_NEXT_BUILD_DIRECTORY,process.env.SEMIO_NEXT_TYPESCRIPT_PROJECT])requireNativeStoragePathV1(products,resolve(import.meta.dirname,path));
const nextConfig = {
  distDir: process.env.SEMIO_NEXT_BUILD_DIRECTORY,
  productionBrowserSourceMaps: policy.sourceMap,
  experimental: { cpus: policy.workers, serverMinification: policy.optimize, staticGenerationMaxConcurrency: policy.workers },
  webpack(config, { dev }) {
    config.resolve.alias = { ...config.resolve.alias, next: nextRoot };
    if (!policy.optimize) config.optimization = { ...config.optimization, ...policy.optimization };
    if (dev) config.plugins.push(rebuildPlugin);
    return config;
  },
  output: undefined,
  serverExternalPackages: ["pg", "pg-boss"],
  typescript: { tsconfigPath: process.env.SEMIO_NEXT_TYPESCRIPT_PROJECT },
};

export default nextConfig;
