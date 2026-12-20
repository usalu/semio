# Assistant Tool Pins Research

This note covers the 8 tools in `assistant-pins-research.json`. Hosts: `darwin-arm64`, `win32-x64`, `linux-x64` (SteamOS, user-level only). Researched on 2026-12-20. Every URL is versioned and was checked with `curl -sI` (HTTP 200, `content-length` = `bytes`). We never ran an installer and never signed in.

## How checksums were obtained

- **official**: the vendor publishes the value.
  - Claude Code `manifest.json`
  - GitHub release asset `digest`
  - Claude apt `Packages` index
  - Antigravity CLI updater manifest (sha512)
- **computed**: we downloaded the full file and hashed it (sha256, sha512, sha1). The files went to a scratch directory, which we deleted afterwards. The curl exit code was 0 and the byte count matched `content-length` every time.
- **Cross-checks**:
  - Homebrew cask sha256 values match our computed ones for Claude macOS zip 19.39161.4, Antigravity dmg 2.42.0 and Cursor macOS zip 3.35.11.
  - The Antigravity CLI sha512 values match its manifest.
  - The Codex app zip hash came out the same on two separate downloads.
  - The local `claude` 2.1.304 binary matches the manifest's darwin-arm64 checksum.

## Per tool

1. **claude-desktop**
   - Source: the Squirrel update bucket `https://downloads.claude.ai/releases/...` (`darwin/universal/RELEASES.json`, `win32/x64/RELEASES`).
   - The documented download links (`claude.ai/api/desktop/.../latest/redirect`, `claude.ai/claude-code/desktop-download`) are behind a Cloudflare bot challenge (`cf-mitigated: challenge`). We did not try to get past it, and a fleet loop can't use them either.
   - macOS: there is no discoverable URL for the installed 19.28495.1. The zip name embeds a hash we can't derive, and `RELEASES.json` lists only the current release. **We pinned the current 19.39161.4 instead.**
   - Windows: the full 19.28495.1 `nupkg` still exists under a flat URL. It is a Squirrel package (`lib/net45/claude.exe` plus `squirrel.exe`). A per-user install via `squirrel.exe --install <dir> --silent` with a hand-written `RELEASES` line is how Squirrel's Setup works, but Anthropic does not document it.
   - The official `ClaudeSetup.exe` asks for admin rights (needed for Cowork) and falls back to an install without Cowork.
   - Linux: **unsupported** on SteamOS. The Linux beta is a Debian/Ubuntu-only `.deb`/apt package that needs root, and the docs say Arch-based systems should use the CLI. The `.deb` pin is kept as `reference`.
2. **claude-cli**
   - Installer: `https://claude.ai/install.sh` uses `https://downloads.claude.ai/claude-code-releases/{version}/manifest.json` and `/{version}/{platform}/claude[.exe]`.
   - Pinned 2.1.304, which is what is installed. The release channels currently point to `latest`=2.1.353 and `stable`=2.1.352.
3. **codex-app**
   - The appcast bootstrap JSON has no URL. The feed was found in `app.asar`: `https://persistent.oaistatic.com/codex-app-prod/appcast.xml` (Sparkle). Production clients query `updates.oaistatic.com/codex/app/appcast` with an installation id; we did not use that.
   - The installed 26.1212.42035 (build 42895) is still listed in the feed, with its Sparkle edSignature.
   - Windows: **unsupported**.
     - Per-user installs come only from the Microsoft Store (`9PLM9XGG6VKS`, `winget install --id 9PLM9XGG6VKS -s msstore`).
     - The enterprise direct MSIX (`ChatGPT-x64.msix`) has an unversioned "latest" URL, no published checksum, and its install step needs admin.
     - Linux: no build.
4. **codex-cli**
   - Pinned GitHub `rust-v0.135.0`.
   - We chose the `codex-package-<triple>.tar.gz` archives, the same format the Homebrew cask uses. They contain `bin/codex[.exe]`, a bundled `rg` and helper resources.
   - Single-binary alternatives also exist in the release, with official digests: `codex-<triple>.tar.gz` containing `codex-<triple>`, and `codex-x86_64-pc-windows-msvc.exe.zip`.
   - The `github.com/.../releases/download/...` URL is the stable pin. It redirects to a short-lived signed `release-assets.githubusercontent.com` URL, which should not be recorded.
5. **antigravity-app**
   - Pinned 2.42.0 build 6194469217894400, the installed version, taken from https://antigravity.google/download.
   - macOS: we pinned the `.zip`, which needs no `hdiutil`. The `.dmg` is listed as `alternate`.
   - Windows: NSIS 3.04 with an `asInvoker` manifest, so it installs per-user. `/S` is the standard NSIS silent switch; Google does not document it.
   - Linux: `tar.gz` containing `Antigravity-x64/antigravity-app`. An AppImage also exists but was not hashed.
6. **antigravity-cli (agy)**
   - Installer: `https://antigravity.google/cli/install.sh` (and `.ps1`). It reads `https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests/<os>_<arch>.json` (latest only, sha512) and installs to `~/.local/bin/agy` (Windows: `%LOCALAPPDATA%\agy\bin\agy.exe`).
   - The archive holds a single file, `antigravity`, which the installer renames to `agy`.
   - **We pinned 1.6.1, not the installed 1.0.14.** A 1.0.14 URL needs a build id we can't discover: the bucket can't be listed and the manifest ignores version parameters.
   - Only `agy --help` and `agy update --help` were run.
7. **cursor-app**
   - Source: the update API `https://api2.cursor.sh/updates/api/download/stable/<platform>/cursor`, which returns JSON with versioned `downloads.cursor.com/production/<commit>/...` URLs.
   - The installed 3.32.10 (commit `0d3b96e…` from `product.json`) returns 403 for every filename we tried. **We pinned the current 3.35.11 instead.**
   - The macOS bundle is now named **`Grok Build.app`**. It has the same bundle id as the installed `Cursor.app` (`com.todesktop.230313mzl4w4u92`), and the Windows setup is `GrokBuildUserSetup`. Detect the app by bundle id, not by path.
   - Windows: Inno Setup user setup (`PrivilegesRequired=lowest`). The silent switches follow the VS Code convention; Cursor does not document them.
   - Linux: AppImage. It needs FUSE; without it, run it with `--appimage-extract-and-run`.
8. **cursor-cli**
   - The installers `https://cursor.com/install` and `https://cursor.com/install?win32=true` (PowerShell) use `https://downloads.cursor.com/lab/<ver>/<os>/<arch>/agent-cli-package.{tar.gz|zip}` plus a `.sha256` sidecar.
   - Pinned 2026.10.22-27dcf5f, the installed version. Its `.sha256` sidecar returns 403, so the checksums were computed by us. The current installer version is 2026.12.15-99da7c2.
   - Extract with `--strip-components=1` into `~/.local/share/cursor-agent/versions/<ver>`, then symlink `agent` and `cursor-agent` into `~/.local/bin`. On Windows, use `%LOCALAPPDATA%\cursor-agent\versions\<ver>`.

## Caveats

- Three pins differ from the installed version (claude-desktop macOS, antigravity-cli, cursor-app). Each such entry has a `pinDeviation` field.
- Silent-install switches marked `silentArgsSource` are installer-framework conventions. They have not been tested on the Windows PC.
- Vendors may delete old builds, as Cursor already did for 3.32.10. Re-check with `curl -sI` before rolling out.
