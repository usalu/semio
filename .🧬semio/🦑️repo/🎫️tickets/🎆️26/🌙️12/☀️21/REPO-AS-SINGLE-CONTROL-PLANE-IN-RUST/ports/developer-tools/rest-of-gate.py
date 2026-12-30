"""📥️ Leads the remaining provisioning sites through the download rule. `--check` only reports; `--typescript` applies only the library files (first step); `--root DIR` applies to another tree."""
import sys
from pathlib import Path

ROOT = Path(sys.argv[sys.argv.index("--root") + 1]) if "--root" in sys.argv else Path(__file__).resolve().parents[9]
CHECK = "--check" in sys.argv
M = "🧰️framework/🛍️products/🦑️repo/🔨️modules"
L = f"{M}/📚️library"
N = f"{M}/🔩️native/🥾️bootstrap"
G = f"{M}/🤝️shared-worktree/🗺️topology/🥾️provision"
R = f"{L}/⚡️caching/🚀️bootstrap/🛠️tools"
files, missing = {}, []


def replace(path, old, new, count=1):
    text = files.setdefault(path, (ROOT / path).read_text(encoding="utf-8"))
    if new in text:
        return
    if text.count(old) != count:
        missing.append(f"{path}: {text.count(old)}x {old[:70]!r}")
        return
    files[path] = text.replace(old, new)


SH = f"{N}/🐚️.sh"
replace(SH, """log() {
  printf '[semio] %s\\n' "$*" >&2
}
""", """log() {
  printf '[semio] %s\\n' "$*" >&2
}

# 🔌️ Refuses a fetch while SEMIO_REPO_DOWNLOADS is off, naming what is missing and where it would come from.
require_downloads() {
  [ "$(printf '%s' "${SEMIO_REPO_DOWNLOADS:-}" | tr '[:upper:]' '[:lower:]')" = off ] || return 0
  log "Downloads are off (SEMIO_REPO_DOWNLOADS=off). Missing: $1 from $2"
  log "Downloads sind abgeschaltet (SEMIO_REPO_DOWNLOADS=off). Es fehlt: $1 von $2"
  return 1
}

# 🙋️ Operating system packages are not locked: a person confirms them, or set SEMIO_SYSTEM_PACKAGES=confirmed beforehand.
confirm_system_packages() {
  require_downloads "$1" "$2" || return 1
  [ "${SEMIO_SYSTEM_PACKAGES:-ask}" = confirmed ] && return 0
  if [ ! -t 0 ]; then
    log "$1 from $2 needs a person: run this in a terminal or set SEMIO_SYSTEM_PACKAGES=confirmed."
    log "$1 von $2 braucht eine Person: in einem Terminal ausführen oder SEMIO_SYSTEM_PACKAGES=confirmed setzen."
    return 1
  fi
  local answer
  printf '[semio] Install %s from %s (size decided by the package manager)? / %s von %s installieren (Größe bestimmt der Paketmanager)? [yes/ja] ' "$1" "$2" "$1" "$2" >&2
  read -r answer
  case "$answer" in yes | ja) return 0 ;; *) return 1 ;; esac
}

# 🙋️ A download this repository holds no hash for is not verified: a person confirms it, or set SEMIO_UNVERIFIED_DOWNLOADS=confirmed beforehand.
confirm_unverified() {
  require_downloads "$1" "$2" || return 1
  [ "${SEMIO_UNVERIFIED_DOWNLOADS:-ask}" = confirmed ] && return 0
  if [ ! -t 0 ]; then
    log "$1 from $2 is not verified (no hash in this repository) and needs a person: run this in a terminal or set SEMIO_UNVERIFIED_DOWNLOADS=confirmed."
    log "$1 von $2 ist nicht verifiziert (kein Hash in diesem Repository) und braucht eine Person: in einem Terminal ausführen oder SEMIO_UNVERIFIED_DOWNLOADS=confirmed setzen."
    return 1
  fi
  local answer
  printf '[semio] %s from %s is not verified. Download it? / %s von %s ist nicht verifiziert. Herunterladen? [yes/ja] ' "$1" "$2" "$1" "$2" >&2
  read -r answer
  case "$answer" in yes | ja) return 0 ;; *) return 1 ;; esac
}

# 📌️ Whether the pinned nightly has no manifest hash in the tool schema.
rustup_manifest_unpinned() {
  local date
  date="$(sed -n 's/^[[:space:]]*channel[[:space:]]*=[[:space:]]*"nightly-\([0-9-]*\)".*/\1/p' "$REPO_ROOT/rust-toolchain.toml" | head -n 1)"
  [ -z "$date" ] || ! grep -qE "\"$date\": *\"[a-f0-9]{64}\"" "$REPO_ROOT/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🧬️schema/🔣️.json"
}
""")
replace(SH, "download_verified() {\n", """download_verified() {
  require_downloads "$(basename "$3")" "$1" || return 1
""")
replace(SH, """      brew install pkg-config cairo pango || log "Homebrew could not install pkg-config, Cairo and Pango."
      brew install --cask font-dejavu || log "Homebrew could not install DejaVu mathematical fonts."
""", """      if confirm_system_packages "pkg-config cairo pango font-dejavu" Homebrew; then
        brew install pkg-config cairo pango || log "Homebrew could not install pkg-config, Cairo and Pango."
        brew install --cask font-dejavu || log "Homebrew could not install DejaVu mathematical fonts."
      fi
""")
replace(SH, """  local manager="$1"
  shift
  case "$manager" in
  apt-get) run_privileged""", """  local manager="$1"
  shift
  confirm_system_packages "$*" "$manager" || return 1
  case "$manager" in
  apt-get) run_privileged""")
replace(SH, "rustup_install_with_retry() {\n", """rustup_install_with_retry() {
  require_downloads "the pinned Rust toolchain" "https://static.rust-lang.org" || return 1
  if rustup_manifest_unpinned; then confirm_unverified "the Rust toolchain" "https://static.rust-lang.org" || return 1; fi
""")
replace(SH, """  until bash "$installer" --version""", """  confirm_unverified ".NET SDK $sdk" "https://builds.dotnet.microsoft.com" || {
    rm -f "$installer"
    return 1
  }
  until bash "$installer" --version""")

PS = f"{N}/🔵️.ps1"
replace(PS, "function Save-VerifiedDownload {", """# 🔌️ Refuses a fetch while SEMIO_REPO_DOWNLOADS is off, naming what is missing and where it would come from.
function Assert-Downloads {
    param([string]$What, [string]$Source)
    if ("$env:SEMIO_REPO_DOWNLOADS".Trim().ToLowerInvariant() -eq "off") {
        throw "Downloads are off (SEMIO_REPO_DOWNLOADS=off). Missing: $What from $Source / Downloads sind abgeschaltet. Es fehlt: $What von $Source"
    }
}

# 🙋️ Packages that are not locked: a person confirms them, or sets SEMIO_SYSTEM_PACKAGES=confirmed beforehand.
function Confirm-SystemPackage {
    param([string]$What, [string]$Source)
    Assert-Downloads -What $What -Source $Source
    if ($env:SEMIO_SYSTEM_PACKAGES -eq "confirmed") { return $true }
    if (-not [Environment]::UserInteractive -or [Console]::IsInputRedirected) {
        Write-Step "$What from $Source needs a person: run this in a terminal or set SEMIO_SYSTEM_PACKAGES=confirmed. / $What von $Source braucht eine Person."
        return $false
    }
    return (Read-Host "Install $What from $Source (size decided by the source)? / $What von $Source installieren? [yes/ja]") -in @("yes", "ja")
}

# 🙋️ A download this repository holds no hash for is not verified: a person confirms it, or sets SEMIO_UNVERIFIED_DOWNLOADS=confirmed beforehand.
function Confirm-Unverified {
    param([string]$What, [string]$Source)
    Assert-Downloads -What $What -Source $Source
    if ($env:SEMIO_UNVERIFIED_DOWNLOADS -eq "confirmed") { return }
    $refusal = "$What from $Source is not verified (no hash in this repository) and needs a person: run this in a terminal or set SEMIO_UNVERIFIED_DOWNLOADS=confirmed. / $What von $Source ist nicht verifiziert und braucht eine Person."
    if (-not [Environment]::UserInteractive -or [Console]::IsInputRedirected) { throw $refusal }
    if ((Read-Host "$What from $Source is not verified. Download it? / Nicht verifiziert. Herunterladen? [yes/ja]") -notin @("yes", "ja")) { throw $refusal }
}

function Save-VerifiedDownload {""")
replace(PS, "    $ProgressPreference = \"SilentlyContinue\"\n    [Net.ServicePointManager]", "    Assert-Downloads -What (Split-Path -Leaf $Destination) -Source $Url\n    $ProgressPreference = \"SilentlyContinue\"\n    [Net.ServicePointManager]")
replace(PS, "    Write-Step \"Installing $Label ($Id)...\"\n", "    if (-not (Confirm-SystemPackage -What \"$Label ($Id)\" -Source \"winget\")) { return }\n    Write-Step \"Installing $Label ($Id)...\"\n")
replace(PS, "    Invoke-RepoCommand -FilePath $UvPath -ArgumentList $arguments", "    if (-not (Confirm-SystemPackage -What \"$ToolName (latest version)\" -Source \"https://pypi.org\")) { return }\n    Invoke-RepoCommand -FilePath $UvPath -ArgumentList $arguments")
replace(PS, "    if (-not (\"Semio.Bootstrap.RustupProcess\" -as [type])) {", "    if ($install) {\n        Assert-Downloads -What \"the pinned Rust toolchain\" -Source \"https://static.rust-lang.org\"\n        $channel = [regex]::Match((Get-Content -LiteralPath (Join-Path $repoRoot \"rust-toolchain.toml\") -Raw), 'channel\\s*=\\s*\"nightly-([0-9-]+)\"').Groups[1].Value\n        $schema = Get-Content -LiteralPath (Join-Path $repoRoot \"🧰️framework\\🛍️products\\🦑️repo\\🔨️modules\\📚️library\\⚡️caching\\🚀️bootstrap\\🛠️tools\\🦀️rustup\\🧬️schema\\🔣️.json\") -Raw -Encoding UTF8\n        if (-not $channel -or $schema -notmatch ('\"' + $channel + '\"\\s*:\\s*\"[a-f0-9]{64}\"')) { Confirm-Unverified -What \"the Rust toolchain\" -Source \"https://static.rust-lang.org\" }\n    }\n    if (-not (\"Semio.Bootstrap.RustupProcess\" -as [type])) {")
replace(PS, "            Write-Step \"Installing .NET SDK $sdk...\"\n", "            Confirm-Unverified -What \".NET SDK $sdk\" -Source \"https://builds.dotnet.microsoft.com\"\n            Write-Step \"Installing .NET SDK $sdk...\"\n")

TOPOLOGY = f"{G}/🐚️.sh"
for label in ["avahi (service discovery of the fleet)", "the NFS server", "the NFS client", "OpenSSH (the fleet mesh runs its own user-level sshd from the distribution binary)"]:
    replace(TOPOLOGY, f'  say "installing {label}"\n', f'  [ "${{SEMIO_REPO_DOWNLOADS:-}}" != off ] || fail "Downloads are off (SEMIO_REPO_DOWNLOADS=off). Missing: {label.split(" (")[0]} from the package manager of this system / Downloads sind abgeschaltet; es fehlt: {label.split(" (")[0]}"\n  say "installing {label}"\n')

replace(".devcontainer/Dockerfile", "ARG NODE_VERSION=24.22.3\n", "ARG NODE_VERSION=24.22.3\nARG SEMIO_REPO_DOWNLOADS=\n\nRUN test \"$SEMIO_REPO_DOWNLOADS\" != off || { echo \"Downloads are off (SEMIO_REPO_DOWNLOADS=off): this image needs apt packages and Node.js / Downloads sind abgeschaltet: dieses Image braucht apt-Pakete und Node.js\" >&2; exit 1; }\n")
replace(".devcontainer/docker-compose.yml", "      dockerfile: Dockerfile\n", "      dockerfile: Dockerfile\n      args:\n        SEMIO_REPO_DOWNLOADS: ${SEMIO_REPO_DOWNLOADS:-}\n")
PACKAGES = [
    "apt-get: build-essential pkg-config libpango1.0-dev libcairo2-dev fonts-liberation fonts-dejavu-extra fonts-noto fonts-noto-mono",
    "  fonts-noto-color-emoji uuid-dev curl ca-certificates git unzip xz-utils libicu-dev procps lldb python3-lldb lsof xdg-utils",
    "  libvulkan1 mesa-vulkan-drivers (dnf, pacman, zypper: linux_toolchain_packages in the native bootstrap)",
    "Homebrew: pkg-config cairo pango font-dejavu",
    "winget: Git.Git GitHub.GitLFS GitHub.cli BurntSushi.ripgrep.MSVC jqlang.jq SQLite.SQLite Python.Python.3.14 LLDB Python and LLVM of",
    "  NativeDebuggerSetupPolicy, Microsoft.DotNet.SDK.9 Microsoft.DotNet.SDK.10 f3d-app.f3d; C++ Build Tools; uv tool ruff (latest)",
    "Not verified (no hash in this repository): .NET SDK archives",
]


def listed(indent):
    return "".join(f"{indent}# {line}\n" for line in PACKAGES)


replace(".devcontainer/docker-compose.yml", '      DEVCONTAINER: "true"\n', '      DEVCONTAINER: "true"\n      SEMIO_REPO_DOWNLOADS: ${SEMIO_REPO_DOWNLOADS:-}\n      # Starting this container confirms these installs for its own system:\n' + listed("      ") + "      SEMIO_SYSTEM_PACKAGES: confirmed\n      SEMIO_UNVERIFIED_DOWNLOADS: confirmed\n")
ACTION = ".github/actions/devcontainer-repo/action.yml"
replace(ACTION, "        inheritEnv: false\n", "        inheritEnv: false\n        # This run confirms these installs for its own throwaway machine:\n" + listed("        ") + "        env: |\n          SEMIO_SYSTEM_PACKAGES=confirmed\n          SEMIO_UNVERIFIED_DOWNLOADS=confirmed\n")
SUITES = ".github/actions/devcontainer-suites/action.yml"
replace(SUITES, "        env: |\n", "        # This run confirms these installs for its own throwaway machine:\n" + listed("        ") + "        env: |\n          SEMIO_SYSTEM_PACKAGES=confirmed\n          SEMIO_UNVERIFIED_DOWNLOADS=confirmed\n")
replace(TOPOLOGY, "native_bootstrap() {\n", "# Provisioning a fleet machine confirms these installs for that machine:\n" + listed("") + "native_bootstrap() {\n")
replace(TOPOLOGY, 'if run_as env "SEMIO_WORKSPACE_ROOT=$WORKTREE" sh -c', 'if run_as env "SEMIO_WORKSPACE_ROOT=$WORKTREE" SEMIO_SYSTEM_PACKAGES=confirmed SEMIO_UNVERIFIED_DOWNLOADS=confirmed sh -c')
replace(f"{G}/🔵️.ps1", "    $env:SEMIO_WORKSPACE_ROOT = $Worktree\n    $errorPreference = $ErrorActionPreference\n", "    $env:SEMIO_WORKSPACE_ROOT = $Worktree\n    # Provisioning a fleet machine confirms these installs for that machine:\n" + listed("    ") + "    $env:SEMIO_SYSTEM_PACKAGES = 'confirmed'\n    $env:SEMIO_UNVERIFIED_DOWNLOADS = 'confirmed'\n    $errorPreference = $ErrorActionPreference\n")

DOWNLOADS = f"{L}/🏗️build/📥️downloads"
replace(f"{DOWNLOADS}/🧬️schema/🔣️.json", '"offlineEnvironment": { "CARGO_NET_OFFLINE": "true", "UV_OFFLINE": "1" }', '"offlineEnvironment": { "CARGO_NET_OFFLINE": "true", "UV_OFFLINE": "1" }, "unverified": { "variable": "SEMIO_UNVERIFIED_DOWNLOADS", "confirmed": "confirmed" }')
replace(f"{DOWNLOADS}/🧬️schema/🔣️.json", '"required": ["switch", "fetch", "queries", "builds"],', '"required": ["switch", "fetch", "unverified", "queries", "builds"],')
replace(f"{DOWNLOADS}/🧬️schema/🔣️.json", '        "queries": {', '        "unverified": { "type": "array", "minItems": 1, "items": { "type": "object", "additionalProperties": false, "required": ["name", "switch", "confirmed", "answer", "outcome"], "properties": { "name": { "type": "string" }, "switch": { "type": ["string", "null"] }, "confirmed": { "type": ["string", "null"] }, "answer": { "type": ["string", "null"] }, "outcome": { "enum": ["admitted", "unverified", "offline"] } } } },\n        "queries": {')
replace(f"{DOWNLOADS}/🧫️fixtures/🔣️.json", '  "queries": [', """  "unverified": [
    { "name": "confirmed beforehand", "switch": null, "confirmed": "confirmed", "answer": null, "outcome": "admitted" },
    { "name": "yes at the terminal", "switch": null, "confirmed": null, "answer": "yes", "outcome": "admitted" },
    { "name": "ja at the terminal", "switch": null, "confirmed": null, "answer": "ja", "outcome": "admitted" },
    { "name": "declined", "switch": null, "confirmed": null, "answer": "n", "outcome": "unverified" },
    { "name": "no terminal", "switch": null, "confirmed": null, "answer": null, "outcome": "unverified" },
    { "name": "offline wins over the confirmation", "switch": "off", "confirmed": "confirmed", "answer": "yes", "outcome": "offline" }
  ],
  "queries": [""")
replace(f"{DOWNLOADS}/📖️texts/🔣️.json", '  "wrongHash":', '  "unverified": { "en": "{name} from {source} is not verified (no hash in this repository) and needs a person: run it in a terminal or set SEMIO_UNVERIFIED_DOWNLOADS=confirmed.", "de": "{name} von {source} ist nicht verifiziert (kein Hash in diesem Repository) und braucht eine Person: in einem Terminal ausführen oder SEMIO_UNVERIFIED_DOWNLOADS=confirmed setzen." },\n  "confirm": { "en": "{name} from {source} is not verified. Type yes to download it.", "de": "{name} von {source} ist nicht verifiziert. Zum Herunterladen ja eingeben." },\n  "wrongHash":')
replace(f"{DOWNLOADS}/🟦️.ts", 'reason: "offline" | "missing" | "wrong-hash",', 'reason: "offline" | "missing" | "wrong-hash" | "unverified",')
replace(f"{DOWNLOADS}/🟦️.ts", "/** ⬇️ Streams a locked artifact", """/** 🙋️ Admits a download without a hash of this repository only when a person confirmed it, beforehand or at the terminal. */
export function confirmUnverifiedDownloadV1(item: DownloadItemV1, environment: Environment = process.env, ask: (question: string) => string | null = question => process.stdin.isTTY ? globalThis.prompt(question) : null): void {
  requireDownloadsV1([item], environment);
  if (environment[policy.unverified.variable] === policy.unverified.confirmed) return;
  const values = { name: item.name, source: item.source }, answer = ask(downloadTextV1("confirm", values, environment))?.trim().toLowerCase();
  if (answer !== "yes" && answer !== "ja") throw new DownloadErrorV1("unverified", [item], downloadTextV1("unverified", values, environment));
}

/** ⬇️ Streams a locked artifact""")
replace(f"{DOWNLOADS}/🧪️tests/🟦️.ts", "import { announceDownloadV1, DownloadErrorV1,", "import { announceDownloadV1, confirmUnverifiedDownloadV1, DownloadErrorV1,")
replace(f"{DOWNLOADS}/🧪️tests/🟦️.ts", 'test("a refusal names everything', """test("a download without a hash needs a person", () => {
  for (const row of fixtures.unverified) {
    let outcome = "admitted";
    try { confirmUnverifiedDownloadV1({ name: "sdk", source: "https://example.test/sdk" }, { ...environment(row.switch), ...(row.confirmed === null ? {} : { SEMIO_UNVERIFIED_DOWNLOADS: row.confirmed }) }, () => row.answer); }
    catch (error) { outcome = error instanceof DownloadErrorV1 ? error.reason : String(error); }
    expect(outcome, row.name).toBe(row.outcome);
  }
});

test("a refusal names everything""")

replace(f"{L}/🏗️build/🧰️tool-setup/⌨️command/🟦️.ts", '    port.step?.("download");\n    const response = await port.fetch(installer.url, signal);', '    confirmUnverifiedDownloadV1({name: ".NET SDK " + sdk, source: "https://builds.dotnet.microsoft.com"}, environment);\n    port.step?.("download");\n    const response = await port.fetch(installer.url, signal);')
replace(f"{L}/🏗️build/🧰️tool-setup/⌨️command/🟦️.ts", 'import {browserExecutableProbeV1}', 'import {confirmUnverifiedDownloadV1} from "../../📥️downloads/🟦️.ts";\nimport {browserExecutableProbeV1}')

GATE5 = 'import {requireDownloadsV1} from "../../../../../🏗️build/📥️downloads/🟦️.ts";\n'
BOOT = f"{R}/🦀️rustup/📥️bootstrap/🟦️.ts"
text = files.setdefault(BOOT, (ROOT / BOOT).read_text(encoding="utf-8"))
if GATE5 not in text:
    lines = text.split("\n")
    at = next((i for i, line in enumerate(lines) if line.startswith(" checkResourceLeaseControl(control);if(!Number.isSafeInteger(maximum)")), None)
    head = next((i for i, line in enumerate(lines) if line.startswith("import")), None)
    if at is None or head is None:
        missing.append(f"{BOOT}: download body not found")
    else:
        lines[at] = ' if(!pin)requireDownloadsV1([{name:url.slice(url.lastIndexOf("/")+1),source:url}]);\n' + lines[at]
        lines.insert(head, GATE5.rstrip("\n"))
        files[BOOT] = "\n".join(lines)
INSTALL = f"{R}/🦀️rustup/📥️installation/🟦️.ts"
text = files.setdefault(INSTALL, (ROOT / INSTALL).read_text(encoding="utf-8"))
if "confirmUnverifiedDownloadV1" not in text:
    anchor = " await withRustupGenerationCustodyV1(workspace,store,control,directory,\"exclusive\",async (scope,control)=>{const fs="
    if text.count(anchor) != 1:
        missing.append(f"{INSTALL}: {text.count(anchor)}x installation anchor")
    else:
        text = text.replace(anchor, ' requireDownloadsV1([{name:"Rust toolchain "+request.channel,source:"https://static.rust-lang.org"}]);\n' + anchor)
        lines = text.split("\n")
        lines.insert(next(i for i, line in enumerate(lines) if line.startswith("import")), GATE5.replace("requireDownloadsV1", "confirmUnverifiedDownloadV1,requireDownloadsV1").rstrip("\n"))
        files[INSTALL] = "\n".join(lines)
replace(INSTALL, "[date],checksum=pinnedManifest??", '[date];if(!pinnedManifest)confirmUnverifiedDownloadV1({name:"Rust distribution manifest "+date,source:url},store.environment);const checksum=pinnedManifest??')

FLEET = f"{L}/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts"
replace(FLEET, "import {announceDownloadV1} from", "import {announceDownloadV1,downloadsOffV1} from")
replace(FLEET, ' const off=environment[policy.offEnvironment]==="off";\n', ' const off=environment[policy.offEnvironment]==="off",offline=off||downloadsOffV1(environment);\n')
replace(FLEET, ' if(!off&&!("remote" in overrides))', ' if(!offline&&!("remote" in overrides))')
replace(FLEET, "remote:off?undefined:remote,", "remote:offline?undefined:remote,")
replace(FLEET, "remote?.authenticated===true&&!off?", "remote?.authenticated===true&&!offline?")

CONSENT = f"{R}/🔐️consent/🟦️.ts"
replace(CONSENT, 'import policy from "./🔣️.json" with {type:"json"};\n', 'import policy from "./🔣️.json" with {type:"json"};\nimport {requireDownloadsV1} from "../../../../🏗️build/📥️downloads/🟦️.ts";\n')
replace(CONSENT, """/** 🚧️ Refuses a download of Nx packages that nobody asked for, naming every package and the one command that fetches them. */
export function requireNxFetchConsentV1(supply:NxToolSupplyV1, registry:string):void {
  if (!supply.missing.length || consented.getStore()) return;
  throw""", """/** 🚪️ The locked Nx packages are fetched visibly by a command that uses Nx, unless downloads are off. */
export function requireNxDownloadsV1(supply:NxToolSupplyV1, registry:string, environment:Readonly<Record<string,string|undefined>>=process.env):void {
  requireDownloadsV1(supply.missing.map(item=>({name:item.name+"@"+item.version, source:registry})), environment);
}

/** 🚧️ A command that only reads never downloads: it names every missing package and the one command that fetches them. */
function refuseNxFetchV1(supply:NxToolSupplyV1, registry:string):void {
  if (!supply.missing.length) return;
  throw""")
replace(CONSENT, """  requireNxFetchConsentV1(supply, registry);
  if (need === "installed") throw""", """  if (need === "fetch-free") return requireNxDownloadsV1(supply, registry, environment);
  refuseNxFetchV1(supply, registry);
  throw""")
TOOLS = f"{R}/🟦️.ts"
replace(TOOLS, "import{requireNxFetchConsentV1,requireNxToolsV1}", "import{requireNxDownloadsV1,requireNxToolsV1}")
text = files.setdefault(TOOLS, (ROOT / TOOLS).read_text(encoding="utf-8"))
if "requireNxFetchConsentV1(" in text:
    files[TOOLS] = text.replace("requireNxFetchConsentV1(", "requireNxDownloadsV1(")
CASES = f"{R}/🔐️consent/🧪️tests/🔣️.json"
replace(CASES, '"cached": false, "consent": false, "need": "fetch-free", "refused": "fetch" },', '"cached": false, "consent": false, "need": "fetch-free", "refused": null },\n    { "name": "missing package, downloads off", "state": "missing", "cached": false, "consent": false, "need": "fetch-free", "downloads": "off", "refused": "offline" },')
replace(CASES, '  "expected": {\n', '  "expected": {\n    "offline": {\n      "en": ["absent-tool@2.0.0", "SEMIO_REPO_DOWNLOADS=off"],\n      "de": ["absent-tool@2.0.0", "SEMIO_REPO_DOWNLOADS=off"]\n    },\n')
TEST = f"{R}/🔐️consent/🧪️tests/🟦️.ts"
replace(TEST, 'const use=()=>requireNxToolsV1(root,row.need as "installed",{},installation);', 'const use=()=>requireNxToolsV1(root,row.need as "installed",row.downloads?{SEMIO_REPO_DOWNLOADS:row.downloads}:{},installation);')
replace(TEST, "expect(renderRepoErrorV1(error,language),row.name).toContain(part);", 'expect(row.refused==="offline"?String(error):renderRepoErrorV1(error,language),row.name).toContain(part);')
replace(TEST, 'cases.expected[row.refused as "fetch"]', 'cases.expected[row.refused as "fetch"|"offline"]')

DEV = f"{L}/🎛️commands/🛠️dev/🟦️.ts"
replace(DEV, '    if (server === "semio") {\n      const config', '''    const inspector = "@modelcontextprotocol/inspector@2.19.0";
    const probe = Bun.spawnSync([process.execPath, "x", "--no-install", inspector, "--help"], { cwd: this.root, stdout: "ignore", stderr: "pipe", timeout: 30_000 });
    if (probe.exitCode !== 0 && probe.stderr.toString().includes("--no-install")) throw refuseDevV1("invalid", "dev.mcp-inspector-absent", { command: `"${process.execPath}" x ${inspector} --help` });
    if (server === "semio") {
      const config''')
replace(f"{L}/🎛️commands/🛠️dev/📖️texts/🔣️.json", '    "dev.original-live-playground-workspace-required": {', '    "dev.mcp-inspector-absent": {\n      "en": "The MCP inspector 2.19.0 is not installed and this command downloads nothing. To fetch it from the package registry, run: {command}",\n      "de": "Der MCP-Inspector 2.19.0 ist nicht installiert und dieser Befehl lädt nichts herunter. Um ihn aus der Paketregistrierung zu laden, ausführen: {command}"\n    },\n    "dev.original-live-playground-workspace-required": {')

SOURCE = f"{L}/🏗️build/🚀️bootstrap/🧪️tests/🔁️source-change/🟦️.test.ts"
replace(SOURCE, 'toContain("requestedScope,left-1)")', 'toContain("{...preparation,restarts:left-1}")')

for problem in missing:
    print("does not fit:", problem)
changed = [path for path, text in files.items() if ("--typescript" not in sys.argv or (path.startswith(L + "/") and not path.startswith(N))) and text != (ROOT / path).read_text(encoding="utf-8")]
if missing:
    sys.exit(1)
for path in changed:
    print("would change" if CHECK else "changed", path)
    if not CHECK:
        (ROOT / path).write_text(files[path], encoding="utf-8")
