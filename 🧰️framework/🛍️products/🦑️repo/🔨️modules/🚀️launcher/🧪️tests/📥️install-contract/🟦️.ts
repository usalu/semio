/**
 * 📥️ TypeScript adapter of the launcher installers: the subject runs the real Bash and PowerShell entries and the native bootstrap, the oracle states the same expectations as SQL that SQLite evaluates.
 * @see https://www.sqlite.org/json1.html
 * @see ../../📥️install/🐚️.sh
 * @see ../../📥️install/🔵️.ps1
 */
import { Database } from "bun:sqlite";
import { deepStrictEqual, ok, strictEqual } from "node:assert";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readlinkSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { delimiter, dirname, join, relative } from "node:path";
import { defineTestAdapter, type AdapterContext } from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
import policy from "../../📥️install/🧬️schema/🔣️.json" with { type: "json" };
import { bootstrapRustupV1 } from "../../📥️install/🟨️.mjs";

const FIXTURE = "shared://📥️install-contract/🔣️.json";
const launcher = join(import.meta.dirname, "..", "..");
const native = join(launcher, "..", "🔩️native", "🥾️bootstrap");
const fleet = join(launcher, "..", "🤝️shared-worktree", "🗺️topology", "🥾️provision");
const powershell = (): string | null => Bun.which(process.platform === "win32" ? "powershell.exe" : "pwsh");
const fixtureOf = (ctx: AdapterContext): any => JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE)));
const read = (root: string, file: string): string => readFileSync(join(root, file), "utf8");

function owned<T>(ctx: AdapterContext, prefix: string, body: (directory: string) => T): T {
  mkdirSync(ctx.workDir, { recursive: true });
  const directory = mkdtempSync(join(ctx.workDir, prefix));
  try {
    return body(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

function dispatchFacts(contains: (haystack: string, needle: string) => boolean): Record<string, boolean> {
  const mode = policy.const.command;
  const shell = read(launcher, "📥️install/🐚️.sh");
  const ps = read(launcher, "📥️install/🔵️.ps1");
  const nativeShell = read(native, "🐚️.sh");
  const nativePs = read(native, "🔵️.ps1");
  const forbidden = ["SEMIO_GO_MIRROR", "SEMIO_GO_ROOT", "GOTOOLCHAIN", "📥️install/🐚", "📥️install\\🐚", "📥️install/🔵", "📥️install\\🔵"];
  return {
    shellDispatch: contains(shell, `exec bash "$here/../../🔩️native/🥾️bootstrap/🐚️.sh" ${mode} "$@"`),
    powershellDispatch: contains(ps, `& $bootstrap -Command ${mode} @PSBoundParameters`),
    powershellDestination: contains(ps, `[string]$${policy.const.destinationOption}`),
    powershellByteOrderMark: ps.charCodeAt(0) === 0xfeff,
    nativeShellMode: contains(nativeShell, `[ "$BOOTSTRAP_COMMAND" = ${mode} ]`),
    nativePowershellMode: contains(nativePs, `$Command -eq "${mode}"`),
    nativeShellDefault: contains(nativeShell, policy.const.defaultDirectory.join("/")),
    nativePowershellDefault: contains(nativePs, policy.const.defaultDirectory.join("\\")),
    noLegacyReferences: [shell, ps, nativeShell, nativePs].every((source) => forbidden.every((token) => !contains(source, token))),
    fleetShell: contains(read(fleet, "🐚️.sh"), `"$WORKTREE/$NATIVE_BOOTSTRAP" ${mode} "$LAUNCHER_BIN"`),
    fleetPowershell: contains(read(fleet, "🔵️.ps1"), `(Join-Path $Worktree $NativeBootstrap) ${mode} -Destination $LauncherBin`),
  };
}

function expectedArguments(database: Database, argument: readonly string[]): string[] {
  const row = database.query("select json_insert(json_array(?1), '$[#]', json_extract(?2, '$[0]')) as argv where json_array_length(?2)=1 union all select json_array(?1) where json_array_length(?2)=0").get(policy.const.command, JSON.stringify(argument)) as { argv: string };
  return JSON.parse(row.argv);
}

function forwardSubject(ctx: AdapterContext, platform: "bash" | "powershell"): { available: boolean; rows: { arguments: string[]; forwarded: string[] }[] } {
  const executable = platform === "bash" ? (process.platform === "win32" ? null : "bash") : powershell();
  if (executable === null) return { available: false, rows: [] };
  return owned(ctx, "launcher-", (scratch) => {
    const name = platform === "bash" ? "🐚️.sh" : "🔵️.ps1";
    const entry = join(scratch, "🚀️launcher", "📥️install", name);
    const target = join(scratch, "🔩️native", "🥾️bootstrap", name);
    mkdirSync(dirname(entry), { recursive: true });
    mkdirSync(dirname(target), { recursive: true });
    copyFileSync(join(launcher, "📥️install", name), entry);
    writeFileSync(target, platform === "bash" ? "printf '%s\\0' \"$@\"\n" : "\ufeffparam([string]$Command,[string]$Destination)\n$result=@($Command); if($PSBoundParameters.ContainsKey('Destination')){ $result+=@($Destination) }; ConvertTo-Json -Compress -InputObject $result\n");
    const rows = fixtureOf(ctx).cases.map((row: any) => {
      const command = platform === "bash" ? ["bash", entry, ...row.arguments] : [executable, "-NoProfile", "-File", entry, ...(row.arguments.length ? ["-Destination", ...row.arguments] : [])];
      const result = Bun.spawnSync(command, { cwd: scratch, stderr: "pipe", stdout: "pipe" });
      strictEqual(result.exitCode, 0, result.stderr.toString());
      const forwarded: string[] = platform === "bash" ? result.stdout.toString().split("\0").slice(0, -1) : (JSON.parse(result.stdout.toString()) as string[]);
      deepStrictEqual(forwarded, row.forwarded);
      return { arguments: row.arguments, forwarded };
    });
    return { available: true, rows };
  });
}

function forwardOracle(ctx: AdapterContext, platform: "bash" | "powershell"): { available: boolean; rows: { arguments: string[]; forwarded: string[] }[] } {
  const available = platform === "bash" ? process.platform !== "win32" : powershell() !== null;
  if (!available) return { available, rows: [] };
  const database = new Database(":memory:");
  try {
    return { available, rows: fixtureOf(ctx).cases.map((row: any) => ({ arguments: row.arguments, forwarded: expectedArguments(database, row.arguments) })) };
  } finally {
    database.close();
  }
}

function coldSubject(ctx: AdapterContext): { available: boolean; rows: Record<string, unknown>[] } {
  if (process.platform === "win32") return { available: false, rows: [] };
  const source = readFileSync(join(native, "🐚️.sh"), "utf8");
  const defs = source.slice(source.indexOf("link_user_tool() {"), source.indexOf("#endregion 🔖️RepoBootstrap"));
  const rows = fixtureOf(ctx).recovery.map((row: any) => owned(ctx, "seed-", (dir) => {
    const bin = join(dir, "launcher");
    const publicBin = join(dir, "public");
    const shell = join(dir, "command");
    const log = join(dir, "calls");
    mkdirSync(bin);
    mkdirSync(publicBin);
    writeFileSync(shell, '#!/bin/sh\nprintf "%s\\n" "$*" >> "$CALLS"\nif [ "$1" = run ] && [ "$2" = repo-mcp:install ]; then exit "$STATUS"; fi\n');
    chmodSync(shell, 0o755);
    symlinkSync(shell, join(bin, "repo"));
    copyFileSync(shell, join(publicBin, "repo"));
    const script = `${defs}\nlog(){ :; }\nverified_repo(){ if [ "$WARM" = 1 ] || [ -f "$CALLS" ]; then printf "%s" "$LOCAL_BIN/repo"; fi; }\ninstall_seed(){ printf "%s" "$1" > "$SEED_PATH"; cp "$TEMPLATE" "$1/repo"; }\nrepo_bootstrap`;
    const result = Bun.spawnSync(["bash", "-eu", "-c", script], { env: { ...process.env, TMPDIR: dir, REPO_ROOT: dir, LOCAL_BIN: publicBin, LAUNCHER_BIN: bin, SKIP_REPO_BOOTSTRAP: "0", CALLS: log, WARM: row.warm ? "1" : "0", STATUS: String(row.installStatus), TEMPLATE: shell, SEED_PATH: join(dir, "seed") } });
    strictEqual(result.exitCode, row.installStatus, result.stderr.toString());
    strictEqual(readlinkSync(join(bin, "repo")), shell);
    strictEqual(existsSync(join(dir, "seed")), row.seedCalls === 1);
    if (row.seedCalls) {
      const seed = readFileSync(join(dir, "seed"), "utf8");
      ok(seed !== bin);
      ok(!existsSync(seed));
    }
    return { name: row.name, status: result.exitCode, seedCreated: existsSync(join(dir, "seed")), launcherKept: true, firstCall: readFileSync(log, "utf8").split("\n")[0] };
  }));
  return { available: true, rows };
}

function coldOracle(ctx: AdapterContext): { available: boolean; rows: Record<string, unknown>[] } {
  if (process.platform === "win32") return { available: false, rows: [] };
  const database = new Database(":memory:");
  try {
    const rows = fixtureOf(ctx).recovery.map((row: any) => {
      const answer = database.query("select ?1 as status, ?2 = 1 as seedCreated, 'run repo-mcp:install' as firstCall").get(row.installStatus, row.seedCalls) as { status: number; seedCreated: number; firstCall: string };
      return { name: row.name, status: answer.status, seedCreated: answer.seedCreated === 1, launcherKept: true, firstCall: answer.firstCall };
    });
    return { available: true, rows };
  } finally {
    database.close();
  }
}

function windowsSubject(ctx: AdapterContext): { available: boolean; rows: Record<string, unknown>[] } {
  const executable = powershell();
  if (executable === null) return { available: false, rows: [] };
  const source = readFileSync(join(native, "🔵️.ps1"), "utf8");
  const scratch = source.slice(source.indexOf("function New-ScratchDirectory"), source.indexOf("function Install-PinnedExecutables"));
  const command = source.slice(source.indexOf("    $cold = [string]::IsNullOrEmpty($bootstrapRepo)"), source.indexOf("    $publicExecutable = & $nodePath $verifier"));
  const rows = fixtureOf(ctx).recovery.map((row: any) => owned(ctx, "ps-seed-", (dir) => {
    const entry = join(dir, "entry.ps1");
    writeFileSync(entry, "\ufeff" + scratch + `
$ErrorActionPreference = "Stop"
$repoRoot = $env:FIXTURE_ROOT
$script:LauncherBin = Join-Path $repoRoot "launcher"
$warm = Join-Path $repoRoot "installed.exe"
[IO.File]::WriteAllText($warm,"verified")
$bootstrapRepo = if ($env:WARM -eq "1") { $warm } else { "" }
$env:Path = "initial"
function Write-Step { param($message) }
function Refresh-CurrentProcessPath {}
function Install-LauncherSeed { param($RepoRoot,$Target)
    if ($Target -eq $script:LauncherBin) { throw "occupied launcher" }
    $script:created = $Target
    [IO.File]::WriteAllText((Join-Path $Target "repo.exe"),"seed")
}
function Invoke-RepoCommand { param($FilePath,$ArgumentList,$WorkingDirectory)
    if (($ArgumentList -join " ") -ne "run repo-mcp:install" -or $WorkingDirectory -ne $repoRoot) { throw "wrong install command" }
    if ($env:WARM -ne "1" -and ($env:Path -split ";")[0] -ne (Split-Path -Parent $FilePath)) { throw "wrong child PATH" }
    $script:body = [IO.File]::ReadAllText($FilePath)
    if ($env:STATUS -ne "0") { throw "fixture failed" }
}
$status = 0
try {
` + command + `
} catch {
    if ($_.Exception.Message -ne "fixture failed") { throw }
    $status = [int]$env:STATUS
}
[ordered]@{status=$status; seed=[bool]$script:created; cleaned=(!$script:created -or !(Test-Path -LiteralPath $script:created)); path=$env:Path; body=$script:body} | ConvertTo-Json -Compress
`);
    const run = Bun.spawnSync([executable, "-NoProfile", "-NonInteractive", "-File", entry], { env: { ...process.env, TMPDIR: dir, TMP: dir, TEMP: dir, FIXTURE_ROOT: dir, WARM: row.warm ? "1" : "0", STATUS: String(row.installStatus) } });
    strictEqual(run.exitCode, 0, run.stderr.toString());
    const answer = JSON.parse(run.stdout.toString());
    deepStrictEqual(answer, { status: row.installStatus, seed: row.seedCalls === 1, cleaned: true, path: "initial", body: row.warm ? "verified" : "seed" });
    return { name: row.name, ...answer };
  }));
  return { available: true, rows };
}

function windowsOracle(ctx: AdapterContext): { available: boolean; rows: Record<string, unknown>[] } {
  if (powershell() === null) return { available: false, rows: [] };
  const database = new Database(":memory:");
  try {
    const rows = fixtureOf(ctx).recovery.map((row: any) => {
      const answer = database.query("select ?1 as status, ?2 = 1 as seed, case when ?3 = 1 then 'verified' else 'seed' end as body").get(row.installStatus, row.seedCalls, row.warm ? 1 : 0) as { status: number; seed: number; body: string };
      return { name: row.name, status: answer.status, seed: answer.seed === 1, cleaned: true, path: "initial", body: answer.body };
    });
    return { available: true, rows };
  } finally {
    database.close();
  }
}

const rustupName = process.platform === "win32" ? "rustup.exe" : "rustup";

function rustupLayout(ctx: AdapterContext): { dir: string; cargo: string; bin: string; search: string } {
  mkdirSync(ctx.workDir, { recursive: true });
  const dir = mkdtempSync(join(ctx.workDir, "rustup-"));
  const bin = join(dir, "tools");
  mkdirSync(bin);
  writeFileSync(join(bin, rustupName), "fixture", { mode: 0o755 });
  return { dir, cargo: join(dir, "cargo"), bin, search: ["", "relative", bin].join(delimiter) };
}

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "installer-dispatch-shares-mode": {
      subject: () => {
        const facts = dispatchFacts((haystack, needle) => haystack.includes(needle));
        for (const [name, value] of Object.entries(facts)) ok(value, name);
        return { projection: { facts } };
      },
      oracle: () => {
        const database = new Database(":memory:");
        try {
          const facts = dispatchFacts((haystack, needle) => (database.query("select instr(?1, ?2) > 0 as found").get(haystack, needle) as { found: number }).found === 1);
          return { projection: { facts } };
        } finally {
          database.close();
        }
      },
    },
    "bash-forwards-destination": { subject: (ctx) => ({ projection: forwardSubject(ctx, "bash") }), oracle: (ctx) => ({ projection: forwardOracle(ctx, "bash") }) },
    "powershell-forwards-destination": { subject: (ctx) => ({ projection: forwardSubject(ctx, "powershell") }), oracle: (ctx) => ({ projection: forwardOracle(ctx, "powershell") }) },
    "cold-setup-keeps-launcher": { subject: (ctx) => ({ projection: coldSubject(ctx) }), oracle: (ctx) => ({ projection: coldOracle(ctx) }) },
    "windows-cold-setup-restores-path": { subject: (ctx) => ({ projection: windowsSubject(ctx) }), oracle: (ctx) => ({ projection: windowsOracle(ctx) }) },
    "seed-compilation-locates-rustup": {
      subject: (ctx) => {
        const { dir, cargo, search } = rustupLayout(ctx);
        try {
          const found = relative(dir, bootstrapRustupV1(cargo, search)).split("\\").join("/");
          let refused = false;
          try {
            bootstrapRustupV1(cargo, "relative");
          } catch (error) {
            refused = String(error).includes("rustup");
          }
          mkdirSync(join(cargo, "bin"), { recursive: true });
          writeFileSync(join(cargo, "bin", rustupName), "fixture", { mode: 0o755 });
          const preferred = relative(dir, bootstrapRustupV1(cargo, search)).split("\\").join("/");
          return { projection: { found, refused, preferred } };
        } finally {
          rmSync(dir, { recursive: true, force: true });
        }
      },
      oracle: (ctx) => {
        const { dir, cargo, search } = rustupLayout(ctx);
        const database = new Database(":memory:");
        try {
          const absolute = (database.query("select value from json_each(?1) where value glob '/*' or value glob '?:[/\\]*'").all(JSON.stringify(search.split(delimiter))) as { value: string }[]).map((row) => row.value);
          const hit = absolute.map((entry) => join(entry, rustupName)).find((candidate) => existsSync(candidate));
          const none = (database.query("select count(*) as total from json_each(?1) where value glob '/*' or value glob '?:[/\\]*'").get(JSON.stringify(["relative"])) as { total: number }).total === 0;
          const found = relative(dir, hit!).split("\\").join("/");
          mkdirSync(join(cargo, "bin"), { recursive: true });
          return { projection: { found, refused: none, preferred: `cargo/bin/${rustupName}` } };
        } finally {
          database.close();
          rmSync(dir, { recursive: true, force: true });
        }
      },
    },
  },
});
