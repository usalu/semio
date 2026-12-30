/** 🔮️ Resolves the repository-pinned test oracle and admits setup only if no usable binary exists. */
import {existsSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {isAbsolute, join, resolve, type PlatformPath} from "node:path";
import {issueRepositoryScriptProvidersV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts";
import {oracleBinaryRelativePathV1, oracleManifest, oraclePlatformKey, oracleToolDirectory} from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔮️oracles/🛠️toolchain/🟦️.ts";

export type Candidate = {source: "ticket" | "environment" | "managed"; path: string};
export type Resolver = {exists(path: string): boolean; version(path: string, version: string): boolean; setup(): Promise<void>};
export function candidates(path: Pick<PlatformPath, "join">, ticket: string, explicit: string | undefined, managed: string, binary: string): Candidate[] {
  const relative = binary.split("/");
  const name = relative.at(-1)!;
  const rows: Candidate[] = [
    {source:"ticket",path:path.join(ticket,"🗑️generated","energyplus-oracle","runtime",name)},
    ...(explicit ? [{source:"environment" as const,path:path.join(explicit,...relative)}] : []),
    {source:"managed",path:path.join(managed,...relative)},
  ];
  return rows;
}

/** 🔐️ Probes every admitted location, then uses the registered setup exactly once and re-probes the managed path. */
export async function resolveCandidate(rows: readonly Candidate[], version: string, access: Resolver): Promise<Candidate> {
  const usable = (row: Candidate) => access.exists(row.path) && access.version(row.path, version);
  const found = rows.find(usable);
  if (found) return found;
  const managed = rows.find(row => row.source === "managed");
  if (!managed) throw Error("No repository-managed EnergyPlus location is available");
  await access.setup();
  if (!usable(managed)) throw Error(`The registered oracle setup did not provide EnergyPlus ${version} at ${managed.path}`);
  return managed;
}

/** 🧾️ Accepts the requested release only from the executable's own version line. */
export function reportsEnergyPlusVersion(output: string, version: string): boolean {
  const lines = output.split(/\r?\n/u).map(line => line.trim()).filter(line => /^EnergyPlus,\s*Version\b/iu.test(line));
  const release = /^EnergyPlus,\s*Version\s+(\d+\.\d+\.\d+)(?:-[0-9a-f]{7,40})?$/iu.exec(lines[0] ?? "");
  return lines.length === 1 && release?.[1] === version;
}

if (import.meta.main) {
  if (!process.env.SEMIO_SCRIPT_PROVIDERS) issueRepositoryScriptProvidersV1(process.env);
  const ticket = import.meta.dir, root = resolve(ticket, "../../../../../../..");
  const tool = oracleManifest(root).tools.find(tool => tool.tool === "openstudio");
  if (!tool || !tool.bundles.energyplus || !tool.binaries.energyplus) throw Error("The Energy oracle manifest does not declare EnergyPlus");
  const platform = oraclePlatformKey();
  if (!tool.platforms[platform]) throw Error(`The pinned Energy oracle has no supported asset for ${platform}`);
  const explicit = process.env.SEMIO_ORACLE_OPENSTUDIO_ROOT;
  if (explicit && !isAbsolute(explicit)) throw Error("Invalid oracle root");
  const rows = candidates({join},ticket,explicit,oracleToolDirectory(root,tool),oracleBinaryRelativePathV1(tool,"energyplus",platform));
  const chosen = await resolveCandidate(rows,tool.bundles.energyplus,{
    exists:existsSync,
    version(path,version) {
      const result = spawnSync(path,["--version"],{encoding:"utf8",timeout:10000,windowsHide:true});
      return !result.error && result.status === 0 && reportsEnergyPlusVersion(`${result.stdout}\n${result.stderr}`, version);
    },
    async setup() {
      console.error("[oracle] No valid local EnergyPlus; requesting the registered pinned oracle setup.");
      const child = Bun.spawn(["repo","run","@semio-tech/energy-oracle-py:oracle-setup"],{stdout:"inherit",stderr:"inherit"});
      const code = await child.exited;
      if (code !== 0) throw Error(`The registered Energy oracle setup failed (${code})`);
    },
  });
  console.log("SEMIO_ENERGYPLUS_PATH="+JSON.stringify(chosen.path));
}
