# 🧭️ Why a nested `repo cache gc` falls back to TypeScript (2026-12-23)

## When the native route is not taken

| condition | needs from the machine | on m07/m13 |
|---|---|---|
| `SEMIO_REPO_SEAL=promote` (`run_native_build`): no native handler answers at all | environment | likely, not proven |
| `--tool`, `--graph-policy`, `--workers` or `--service` among the words (`route`) | arguments | no: the collector passes none |
| no checkout: `SEMIO_WORKSPACE_ROOT`, `REPO_ROOT`, else the working directory must lie below a `package.json` with workspaces and a `📋️project.json`, both plain files | root, working directory | unlikely: the error names the checkout path |
| launcher registry missing or refused by the binary's schema | replicated file | unlikely: the old binary accepts the hub's copy |
| language protocol or language not resolvable | replicated file, `SEMIO_LANGUAGE` | unlikely: the collector sets `en` |
| no cancellation observer | process signals | unlikely |

## How the worker calls it

- `process.env.SEMIO_REPO_BINARY || "repo"`, working directory and `SEMIO_WORKSPACE_ROOT` = the checkout, `SEMIO_LANGUAGE=en` when unset, everything else inherited.
- The LaunchAgent `tech.semio.fleet.worker-status` sets `PATH=/usr/local/bin:…`, the workspace root and the language; no seal mode. The background refresh of the sealed trampoline sets `SEMIO_REPO_SEAL=promote`.
- `sidecars.json` and `sidecar-code.json` do not carry the environment of a role, so the mode of the worker's role was not observed. On the hub the running door roles have `sealed`.

## Checks

- The old binary (fb1d489b), copied outside the installation so that nothing takes over, answers the command natively. (An earlier run from inside `repo/g/` was not conclusive: it hands over to the active generation.)
- Hub, `SEMIO_REPO_SEAL=promote`, empty store, dry run: the command did not answer natively; it went to the script path, waited for a promotion and ended with exit 1. The promotion was blocked (`encodeSized` missing in the live tree; no pointer moved), so the worker's exact `--store` message was not reached.

## Fix (staged, not landed)

`~/.local/share/semio/disk-stage/nested-repo-seal`: `nativeChildEnvironmentV1` turns `promote` into `sealed` for the nested command, as `nativeLeaseEnvironmentV1` already does for the lease protocol. Test: 13/1 before, 14/0 after. Type check not run.
