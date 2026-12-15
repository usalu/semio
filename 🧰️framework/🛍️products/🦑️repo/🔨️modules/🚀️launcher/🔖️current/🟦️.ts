import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import policy from "./🔣️.json" with {type: "json"};

/** 🔖️ The version of the launcher that `repo --version` printed, or `undefined` when it names none. */
export function launcherVersionOfV1(output: string): string | undefined {
  return /^repo launcher (\d+\.\d+\.\d+)\b/imu.exec(output)?.[1];
}

/** 🏷️ The version the Go launcher of this checkout declares (`const Version`), the one source every launcher front end reports; `undefined` when `source` declares none. */
export function declaredLauncherVersionV1(source: string): string | undefined {
  return /^const Version = "(\d+\.\d+\.\d+)"$/mu.exec(source)?.[1];
}

/** 📖️ Reads the declared launcher version of the checkout at `root`, refusing a checkout that declares none. */
export function checkoutLauncherVersionV1(root: string): string {
  const version = declaredLauncherVersionV1(readFileSync(join(root, policy.versionSource), "utf8"));
  if (version === undefined) throw new Error(`No launcher version declared in ${policy.versionSource}`);
  return version;
}

/** ⚖️ Orders two `major.minor.patch` versions: negative when `left` is older. */
export function compareLauncherVersionsV1(left: string, right: string): number {
  const [a, b] = [left, right].map(version => version.split(".").map(Number));
  for (let index = 0; index < 3; index++) if (a![index] !== b![index]) return a![index]! - b![index]!;
  return 0;
}

/** 🩺️ Judges the output of the installed launcher against the minimum this checkout declares: an output without a version is a launcher older than every versioned one; `seed` marks the bootstrap seed (`seedPattern`), which runs no native command such as `repo cargo`. */
export function launcherVerdictV1(output: string, minimum: string = policy.minimumLauncher): Readonly<{current: boolean; installed: string; seed: boolean}> {
  const installed = launcherVersionOfV1(output);
  return Object.freeze({current: installed !== undefined && compareLauncherVersionsV1(installed, minimum) >= 0, installed: installed ?? "?", seed: new RegExp(policy.seedPattern, "imu").test(output)});
}

/** 🗣️ The refusal text per language, naming the installer of this platform. */
export function staleLauncherTextsV1(installed: string, platform: NodeJS.Platform = process.platform, minimum: string = policy.minimumLauncher): Readonly<{en: string; de: string}> {
  const command = platform === "win32" ? policy.installers.win32 : policy.installers.posix, fill = (row: string) => row.replace("{installed}", installed).replace("{minimum}", minimum).replace("{command}", command);
  return Object.freeze({en: fill(policy.texts.stale.en), de: fill(policy.texts.stale.de)});
}

/** 🗣️ The refusal in every language, naming the installer of this platform. */
export function staleLauncherRefusalV1(installed: string, platform: NodeJS.Platform = process.platform, minimum: string = policy.minimumLauncher): string {
  const texts = staleLauncherTextsV1(installed, platform, minimum);
  return `${texts.en}\n${texts.de}`;
}

/** 🚫️ The typed refusal of a stale installed launcher: a boundary renders `texts` in the chosen language with the fix command and exits non-zero, never as an internal error.
 * @see ../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🧬️schema/🔣️.json TypedRefusals */
export class StaleLauncherRefusedV1 extends Error {
  readonly texts: Readonly<{en: string; de: string}>;
  constructor(texts: Readonly<{en: string; de: string}>) {super(texts.en); this.name = "StaleLauncherRefused"; this.texts = texts;}
}

/** 🔌️ Asks the launcher binary `program` for its version from outside every checkout, so no language or repository is needed; `undefined` when it cannot be started. */
export function probeLauncherBinaryV1(program: string, environment: Readonly<Record<string, string | undefined>> = process.env): string | undefined {
  const {SEMIO_WORKSPACE_ROOT: _root, ...rest} = environment;
  const result = spawnSync(program, ["--version"], {cwd: tmpdir(), env: rest as NodeJS.ProcessEnv, encoding: "utf8", timeout: policy.probeTimeoutMilliseconds, windowsHide: true});
  return result.error ? undefined : `${result.stdout ?? ""}`;
}

/** 🔌️ Asks the launcher on the `PATH` for its version. */
export function probeInstalledLauncherV1(environment: Readonly<Record<string, string | undefined>> = process.env): string | undefined {
  return probeLauncherBinaryV1("repo", environment);
}

/** 🛡️ Refuses to publish a new dependency generation while the installed launcher is older than this checkout needs; no installed launcher cannot be stranded and passes. */
export function requireCurrentLauncherV1(probe: () => string | undefined = probeInstalledLauncherV1): void {
  const output = probe();
  if (output === undefined) return;
  const verdict = launcherVerdictV1(output);
  if (!verdict.current) throw new StaleLauncherRefusedV1(staleLauncherTextsV1(verdict.installed));
}
