# Tool Accounts per Worker

No email address, name or token appears in this file, in the records or in any log. Accounts are compared only by a 12-digit fingerprint.

## What was built

- **Record** `🧬️accounts.json` (schema-first): per machine and tool (`claude-desktop`, `claude-cli`, `codex-app`, `codex-cli`, `antigravity-app`, `antigravity-cli`, `cursor-app`, `cursor-cli`) it holds `supported`, `installed`, `version`, `signedIn` (true/false/null), `plan` and `fingerprint`.
  - The fingerprint is HMAC-SHA-256 of the provider account id under the fleet salt `<store>/v1/fleet/accounts-salt`.
  - Every string field has a pattern without `@`, and `assertAccountsPrivateV1` refuses any record holding `@` before it is published. The fleet reader skips such files.
  - The schema also carries the catalog (names, platforms, where to sign in, en/de) and the policy.
- **Probe and publisher** `🟨️accounts.mjs` (+ `.d.mts`): only local, read-only reads, no network.
  - The publisher runs in `serve` next to the identity publisher and writes `<store>/v1/origins/<origin>/accounts.json` at start and every 10 minutes.
  - Errors are redacted before they are logged.
  - CLI commands: `show`, `view`, `publish`, `reveal <tool>` (live email, stdout only) and `logins <store> --language en|de`.
- **Service ops** in `🧬️service.json` and `🟨️status.mjs`:
  - `accounts` returns the live record and the catalog.
  - `account-reveal` returns one tool's email live. It is audited in `access.jsonl` without the email.
  - `🟨️accounts.mjs` is now part of the implementation digest, so a changed reader restarts the service.
- **Clients**: a "Tool accounts / Werkzeugkonten" tab in macOS (`🍎️macos/Accounts.swift`) and Windows (`🪟️windows/Accounts.cs`).
  - A "Show email" button displays the address only in the window. It is cleared on refresh, selection change and close.
  - The Windows tray also publishes the record every 10 minutes, because Windows has no Node service.
- **Installs** `🤖️assistants/🔣️.json` (+ schema, `🟨️.mjs`): pinned per-user downloads checked by sha256 and size, run by `repo tools setup all` (ready stage `tools`).
  - There are 8 new rows in `tool-setup/🔣️.json` and a group `assistants` in both roles.
  - The pins file is an input of the `tools` stage.
  - A tool already installed in any version is left alone. Only missing tools get the pin.
- **Tests**: `🧪️accounts.json` + `🧪️accounts.test.ts` (fixtures for macOS, Windows and Linux; schema checked by Ajv; fingerprints computed independently with Python's `hmac`). Negative tests fail if an address appears in the record, a publish, a published file, the publisher's failure log, the live `show` output of this Mac or the service audit log.
  - Also `🤖️assistants/🧪️install.json` + `🧪️install.test.ts` (pins schema, registry rows, verify decisions, sha256 matching `shasum`, an end-to-end binary and package install into a temporary home).
  - The `status`, `tool-setup` and role-scope suites were updated and pass.

## Local read-only sources per tool

| Tool | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Claude desktop | Claude.app (bundle id). Signed in = unexpired `sessionKey` cookie in `~/Library/Application Support/Claude/Cookies` (SQLite opened immutable, values never read). Account = `lastKnownAccountUuid` in `config.json`. | `%LOCALAPPDATA%\AnthropicClaude\claude.exe`, uninstall registry or Appx; same cookie and config under `%APPDATA%\Claude` | not available |
| Claude Code CLI | `claude --version`, `claude auth status` (JSON, clean environment), `oauthAccount.accountUuid` in `~/.claude.json` | same, `claude.exe` | same |
| Codex app / CLI | ChatGPT.app or Codex.app with bundle id `com.openai.codex`; `codex --version`; account from `~/.codex/auth.json` (id_token claims decoded locally: plan, user id) | Store app (Appx); `codex.exe` | CLI only |
| Antigravity app / CLI (`agy`) | `Antigravity.app`; `agy --version`. Signed in = Keychain item `gemini`/`antigravity` exists (attributes only). Account = last login of `app_storage.json`. | Credential Manager `gemini:antigravity` (`cmdkey /list`) | installed: yes; signed in: unknown (no read-only signal without the secret) |
| Cursor app | Cursor.app or Grok Build.app (bundle id). `state.vscdb`: token length, membership type, auth id. | `%LOCALAPPDATA%\Programs\cursor`, uninstall registry | `~/Applications/Cursor-*.AppImage`; signed in: unknown unless `state.vscdb` exists |
| Cursor CLI | `cursor-agent --version`; Keychain item `cursor-access-token` exists | `cursor-agent.cmd`, `auth.json` or Credential Manager | `~/.config/cursor/auth.json` |

## Installs (pins and caveats)

Download URLs, checksums and how each was found are in [assistant-pins-research.md](assistant-pins-research.md).

- **macOS (darwin-arm64):** all 8 tools install per user.
  - Apps go to `/Applications` when it is writable, otherwise `~/Applications`, and their bundle id is checked.
  - CLIs go to `~/.local/bin`.
- **Windows:**
  - Claude desktop uses Squirrel `--install` with the RELEASES line that Squirrel's own setup writes. This is not documented by the vendor.
  - Antigravity (NSIS `/S`) and Cursor (Inno `/VERYSILENT`) use standard switches that the vendors do not document.
  - The CLIs go to `%USERPROFILE%\.local\bin`, which is added to the user PATH.
  - **Codex app:** the readiness loop reports a manual step (Microsoft Store, product 9PLM9XGG6VKS). There is no pinnable per-user installer.
- **Linux (Steam Deck):** the CLIs, Antigravity (tar.gz into `~/.local/share/antigravity/<version>`) and the Cursor AppImage install. Claude desktop and the Codex app do not exist for Linux.
- **Pins newer than this Mac's copies:** Claude desktop macOS 19.39161.4, agy 1.6.1 and Cursor 3.35.11. Older versions are no longer downloadable.

## Where to log in (from the published records)

Regenerate with `sh logins.sh` (English) or `sh logins.sh /Users/Shared/semio-store de` (German).

Status when written (2026-12-20, about 05:45): only **g1-m02, g1-m15, g1-m16** had published. Other workers publish as soon as the readiness loop runs their `worker-status` stage, which reinstalls and restarts the service on the changed implementation digest. Their `tools` stage then installs the missing tools.

At that time many workers were held in earlier stages (native, dependencies, repo-mcp), refused by the launcher, offline (g1-m05 Windows, g1-m01), or retired (g1-m19). Rows marked "install (readiness loop)" become "sign in" once that stage has run. A row marked "(stale)" is older than 30 minutes.

| Machine | Tool | Version | State | Where to sign in | Plan | Fingerprint |
| --- | --- | --- | --- | --- | --- | --- |
| semio-g1-m02 | Antigravity | 2.31.2 | sign in | Open Antigravity and sign in with Google | – | – |
| semio-g1-m16 | Antigravity | 2.42.0 | sign in | Open Antigravity and sign in with Google | – | – |
| semio-g1-m16 | Cursor | 3.32.10 | sign in | Open Cursor and sign in (Settings › Account) | – | – |
| semio-g1-m16 | Cursor CLI | 2026.11.22-e9042b2 | sign in | Run `cursor-agent login` in a terminal | – | – |
| semio-g1-m02 | Claude Code CLI | – | install (readiness loop) | then: Run `claude` in a terminal, then `/login` | – | – |
| semio-g1-m02 | Codex CLI | – | install (readiness loop) | then: Run `codex login` in a terminal | – | – |
| semio-g1-m02 | Antigravity CLI | – | install (readiness loop) | then: Run `agy` in a terminal and follow the Google sign-in (shares the sign-in of the Antigravity app) | – | – |
| semio-g1-m15 (stale) | Claude Code CLI | – | install (readiness loop) | then: Run `claude` in a terminal, then `/login` | – | – |
| semio-g1-m15 (stale) | Codex CLI | – | install (readiness loop) | then: Run `codex login` in a terminal | – | – |
| semio-g1-m15 (stale) | Antigravity | – | install (readiness loop) | then: Open Antigravity and sign in with Google | – | – |
| semio-g1-m15 (stale) | Antigravity CLI | – | install (readiness loop) | then: Run `agy` in a terminal and follow the Google sign-in (shares the sign-in of the Antigravity app) | – | – |
| semio-g1-m15 (stale) | Cursor | – | install (readiness loop) | then: Open Cursor and sign in (Settings › Account) | – | – |
| semio-g1-m15 (stale) | Cursor CLI | – | install (readiness loop) | then: Run `cursor-agent login` in a terminal | – | – |
| semio-g1-m16 | Claude Code CLI | – | install (readiness loop) | then: Run `claude` in a terminal, then `/login` | – | – |
| semio-g1-m16 | Antigravity CLI | – | install (readiness loop) | then: Run `agy` in a terminal and follow the Google sign-in (shares the sign-in of the Antigravity app) | – | – |
| semio-g1-m02 | Claude | 19.39161.4 | signed in | – | – | b866a9edf077 |
| semio-g1-m02 | Codex | 26.1215.41732 | signed in | – | promax | e3eff53e5f04 |
| semio-g1-m02 | Cursor | 3.31.15 | signed in | – | ultra | a724b46a3934 |
| semio-g1-m02 | Cursor CLI | 2026.11.22-e9042b2 | signed in | – | – | – |
| semio-g1-m15 (stale) | Claude | 19.39161.4 | signed in | – | – | 445f92932f65 |
| semio-g1-m15 (stale) | Codex | 26.1215.41732 | signed in | – | promax | 95ee7557844a |
| semio-g1-m16 | Claude | 19.28495.1 | signed in | – | – | 445f92932f65 |
| semio-g1-m16 | Codex | 26.1215.41732 | signed in | – | promax | 95ee7557844a |
| semio-g1-m16 | Codex CLI | 0.172.0 | signed in | – | promax | 95ee7557844a |

## Notes

- Fingerprints show at a glance which workers share an account. In the table above, g1-m15 and g1-m16 share the Claude account (`445f92932f65`) and the OpenAI account (`95ee7557844a`), while g1-m02 uses different ones.
- The full email is shown only in the local client's "Show email" (macOS menu bar, Windows tray), read live from the tool's own config.
- The fleet salt was created by the first publish at `/Users/Shared/semio-store/v1/fleet/accounts-salt`. It is random hex, not an address.
