import { accessSync, constants, statSync } from "node:fs";
import { join, relative, resolve, sep } from "node:path";
import type { BuildMode } from "@semio-tech/process/build-mode";
import { repositoryCachePartitionRootDataV1 } from "../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts";
import { PLUGIN_HOST_IMPORT } from "../🧾️contract/🟦️.ts";
import { missingProducedOutputV1 } from "../🧾️produced-outputs/🟦️.ts";

/** 🦀️ Native executable name of the jco-identical component transpile for a platform. */
export function nativeTranspileBinaryNameV1(platform: string = process.platform): string {
  return platform === "win32" ? "semio-native-transpile.exe" : "semio-native-transpile";
}

/** 📍️ Publication path owned by the selected native transpile compiler mode and platform. */
export function nativeTranspilePublicationPathV1(repoRoot: string, mode: BuildMode, platform: string): string {
  return join(repositoryCachePartitionRootDataV1(repoRoot, "products"), "browser", mode, "tools", "native-transpile", platform, nativeTranspileBinaryNameV1(platform));
}

function nativeTranspilePathV1(repoRoot: string, mode: BuildMode, override: string | undefined, platform: string): string {
  return override ? resolve(repoRoot, override) : nativeTranspilePublicationPathV1(repoRoot, mode, platform);
}

function nativeTranspileExecutableExistsV1(path: string): boolean {
  try {
    const stat = statSync(path);
    if (!stat.isFile() || stat.size === 0) throw Error(`Native transpile executable is invalid at ${path}`);
    accessSync(path, constants.X_OK);
    return true;
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return false;
    throw error;
  }
}

/** 🧭️ Selects the exact tool to prepare and refuses a missing configured override. */
export function nativeTranspileRequiresBuildV1(repoRoot: string, mode: BuildMode, environment: Readonly<Record<string, string | undefined>> = process.env, platform: string = process.platform, exists = nativeTranspileExecutableExistsV1): boolean {
  const override = environment.SEMIO_NATIVE_TRANSPILE_BIN;
  const path = nativeTranspilePathV1(repoRoot, mode, override, platform);
  if (exists(path)) return false;
  if (override) throw Error(`Configured native transpile does not exist at ${path}`);
  return true;
}

/** 🔍️ Resolves the configured executable or the selected native transpile publication. */
export function nativeTranspileBinaryV1(repoRoot: string, mode: BuildMode = "release", environment: Readonly<Record<string, string | undefined>> = process.env, platform: string = process.platform): string {
  const path = nativeTranspilePathV1(repoRoot, mode, environment.SEMIO_NATIVE_TRANSPILE_BIN, platform);
  if (!nativeTranspileExecutableExistsV1(path)) throw missingProducedOutputV1("native-transpile", path.startsWith(repoRoot + sep) ? relative(repoRoot, path) : path);
  return path;
}

/** 🧾️ The command line of one component transpile: jco's `transpile <component> -o <dir> --name <name> --instantiation async --map ...` surface, executed natively. The module is an explicit instantiation factory, so one parsed module serves every activation, each activation passes its own host and core modules, and no instance state lives in module scope where the browser's module map would keep it for the page's lifetime. */
export function nativeTranspileArgsV1(component: string, outDir: string, componentBase: string, maps: readonly string[]): readonly string[] {
  return ["transpile", component, "-o", outDir, "--name", componentBase, "--instantiation", "async", ...maps.flatMap((map) => ["--map", map])];
}

/** 🗺️ The import maps of every plugin component: the pure and host-async framework worlds share one shim module. */
export const PLUGIN_COMPONENT_IMPORT_MAPS_V1: readonly string[] = [`semio:framework/pure=${PLUGIN_HOST_IMPORT}`, `semio:framework/host-async=${PLUGIN_HOST_IMPORT}`];
