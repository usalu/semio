# 🩺️ Offload 401 Audit (2026-12-14, g1-m06)

Read-only audit. No files edited, no git writes, no processes killed. Secret values were not printed; only names, existence and mtimes.

## What happened

A sourcing build reported that `semio_plugin_instance_construction` needed more memory than this machine has, and no larger machine took it within 19 s. The cache added: "the cache health endpoint returned HTTP 401".

## 1. Code that calls the health endpoint

Path: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts`

- `probeCacheHealthV1` (around line 131) sends `GET <cacheEndpoint>/healthz` through a `transport` fetch. It sets no authorization header itself.
- `openOffloadSessionV1` (around line 178) calls the probe once per attempt. The result is written to the decline memo (`declined`, reason `infrastructure`) and surfaced as `cacheHealthTextV1` ("the cache health endpoint returned HTTP 401").
- The `transport` is `remoteCacheFetchV1(...)` from `🧰️framework/.../🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts` (around line 134). That wrapper adds the credential.

## 2. Which credential is sent, and from where

Resolution order in `remoteCacheFetchV1`:

1. **Signed request (default for this fleet).** When the endpoint is named in the local fleet facts and the `cache-read` key loads, every request is signed with the machine's role key. No secret travels. Signer: `🛰️fleet/🪪️identity/🟦️.ts`.
   - Key file: `/Users/ueli/Documents/semio/.cache/f/identity/cache-read.key` (role key, file `identity/` directory is per-machine).
   - Public registration: `/Users/ueli/Documents/semio/.cache/f/identity/registration.json` (origin `g1-m06`, sequence 1).
2. **Bearer token (fallback).** An operator token from the env var named by the policy: `SEMIO_REMOTE_CACHE_TOKEN` (default `tokenEnvironment`, from the remote-cache policy). The variable is set in this environment (checked by name only).

## 3. Token and key files on this machine

| Item | Present | mtime |
|---|---|---|
| `.cache/f/identity/cache-read.key` | yes | Nov 13 23:44 (about 31 days old) |
| `.cache/f/identity/registration.json` | yes | Nov 13 23:44 |
| `SEMIO_REMOTE_CACHE_TOKEN` (env) | set | n/a (env, no file) |

The key files have not been rotated since Nov 13. Registration sequence 1 matches the group store's `fleet-auth.json`, so the credential is not stale in the rotation sense.

## 4. Root cause

**The machine is retired in the group store.** The file `/Volumes/semio-store/v1/origins/g1-m06/retired.json` reads:

- `retired: true`, `by: g1-server`, `wallMs` 1797050497485 (Dec 12 05:41 local).
- reason: `stale-base-write`. Old publisher code with a snapshot-jumped tree republished old file contents over newer edits (lane SW). Paused until the machine runs the stale-base guard (publish level 2).
- stated undo: `bun sw-retire.ts g1-m06 undo` (run by the group-store owner, not from this audit).

The client has already seen this. `/Users/ueli/Documents/semio/.cache/f/remote-cache-client/refusal.json` holds a **write** hold with `cause: "retired"`, `attempts: 66`, and a stamp that embeds the same `wallMs` as `retired.json`. The server refused writes from this origin repeatedly.

Per the server design (`fleet/🪪️identity` doc at the signature check), a retired origin keeps only `cache-read`. The health probe is a GET and is signed with `cache-read`, so retirement should not, by design, produce a 401 on `/healthz`. I could not confirm the exact 401 source:

- The configured endpoint is not reachable from this machine (both an anonymous and a token GET to `/healthz` returned curl code 000). I did not reproduce the response.
- The server's own `/healthz` branch (`🖥️server/🟦️.ts` line 434) answers without auth, so a 401 there likely comes from a gateway or a different build in front of the endpoint, or from a gate that also covers the health route (the access test expects health to be closed to outsiders).

**Most likely reason:** the group store retired this origin on Dec 12, and the endpoint refuses its signed requests with 401. The retirement is deliberate and is not a key expiry.

Secondary effect: the probe's 401 is memoized as `infrastructure` (not as `retired`), so the decline reads as a generic cache-health fault and blocks offload for the decline memo window.

## 5. Recommended fix

1. **Human owner (required).** Re-admission needs the group-store owner (`g1-server`). Do not undo the retirement from a build. The retirement is a security control that only the fleet operator manages. Re-admit only after this machine runs the stale-base guard (publish level 2), as the retirement reason requires.
2. **Code (this repo, no human needed).** In `offload/🟦️.ts`, when `classifyCacheRefusalV1(root)` returns `retired` (or the probe gets 401/403 with a retired origin), record the decline with cause `retired` and a clear "machine retired from the fleet" detail, instead of a generic `infrastructure` health fault. This makes the 19 s wait and the blocked memo visible as a retirement, not a network problem.
3. **Check before re-admitting.** Confirm `g1-server` status for `g1-m06` and that the stale-base guard is in this machine's publish code, then ask the operator to run the undo.

## Human-owner needed?

**Yes.** Re-admitting g1-m06 is a fleet-security decision owned by `g1-server` (the operator who retired it). The code fix in point 2 can be done by a developer without the operator, but the offload will keep failing on this machine until the operator re-admits it or the build is routed to another machine.

## Items not verified

- The exact server response to `/healthz` (endpoint unreachable from here).
- Server-side logs for the 401.
- The contents of `/Users/ueli/Documents/semio/.cache/f/cache-facts.json` (mode 0600, not read).
