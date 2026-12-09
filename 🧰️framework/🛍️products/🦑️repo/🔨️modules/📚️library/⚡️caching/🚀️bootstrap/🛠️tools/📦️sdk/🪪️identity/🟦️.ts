import {createHash} from "node:crypto";
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";
/** 🧷️ Exact device and inode evidence retained from a bigint stat. */
export interface NxSdkPhysicalFileIdentityV1{readonly device:bigint;readonly inode:bigint}
const installIdentityV1=(tag:string,environment: { platform: string; architecture: string; libc: string }, files: ReadonlyMap<string, Uint8Array>): string => {
  const hash = createHash("sha256").update(tag), field = (value: Uint8Array | string) => { const bytes = typeof value === "string" ? Buffer.from(value) : value; hash.update(`${bytes.byteLength}:`).update(bytes); };
  for (const value of [environment.platform, environment.architecture, environment.libc]) field(value);
  for (const [name, bytes] of files) { field(name); field(bytes); }
  return hash.digest("hex");
};
/** 🧮️ Keys installed dependency and patch bytes independently of installer implementation edits and of the authorizer bundle that runs beside the installation. */
export function nxToolingInstallIdentityV1(environment: { platform: string; architecture: string; libc: string }, files: ReadonlyMap<string, Uint8Array>): string { return installIdentityV1("nx-tooling-install-v5\0", environment, files); }
/** 🕰️ Names the install key of the generations published before the key stopped covering the authorizer digest manifests (`.semio-authorizer-source.json`, `.semio-authorizer-compiler.json`, in that order before the SDK material); only retirement may use it, nothing that runs or reuses a generation. */
export function nxToolingRetiredInstallIdentityV1(environment: { platform: string; architecture: string; libc: string }, files: ReadonlyMap<string, Uint8Array>): string { return installIdentityV1("nx-tooling-install-v4\0", environment, files); }
/** 🔖️ Keys one compiled authorizer bundle by the dependency generation it runs beside and by the exact digest manifests of its source and compiler closures, so a library edit changes this key and never the installation key. */
export function nxAuthorizerBundleIdentityV1(dependencies: string, files: ReadonlyMap<string, Uint8Array>): string {
  if (!/^[a-f0-9]{64}$/u.test(dependencies)) throw refuseCachingV1("invalid","bootstrap.exact-dependency-generation-identity-required");
  const hash = createHash("sha256").update("nx-authorizer-bundle-v1\0"), field = (value: Uint8Array | string) => { const bytes = typeof value === "string" ? Buffer.from(value) : value; hash.update(`${bytes.byteLength}:`).update(bytes); };
  field(dependencies);
  for (const [name, bytes] of files) { field(name); field(bytes); }
  return hash.digest("hex");
}
