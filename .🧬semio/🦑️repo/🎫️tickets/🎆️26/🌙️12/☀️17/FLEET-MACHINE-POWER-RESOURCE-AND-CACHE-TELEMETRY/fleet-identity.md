# Fleet identity: one name, address and RustDesk ID per machine

Goal: all names, addresses and RustDesk IDs of plugs, machines and hosts are consistent; every worker has its RustDesk ID.

## Decision

The canonical machine name is the fleet name `semio-<origin>` (`fleetNameV1`). The OS ComputerName, LocalHostName, HostName, the Shelly outlet name and the DHCP name all equal it. The hardware description is a separate attribute, never a name. The OS host name is no identity (duplicates are detected).

## Design (module W = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/`)

- `🧬️identity.json` (schema), `🟨️identity.mjs`/`.d.mts`: the status service writes `origins/<origin>/identity.json` atomically (temp file, rename) at start and every 10 minutes (`startIdentityPublisherV1`, hooked into `serveWorkerStatusV1` in `🟨️status.mjs`). Origin from the mesh `origin.json`, store root from `.cache/f/machine.json`. Machine-local reads only: macOS `scutil`, `system_profiler SPHardwareDataType -json`, `sw_vers`, `networksetup -listallhardwareports` (node and `ifconfig` return the dummy MAC 02:00:00:00:00:00 on macOS); Linux `hostnamectl --pretty`, `/etc/hostname`, `/sys/class/dmi/id`, `/etc/os-release`; Windows one PowerShell `Get-CimInstance` call and `COMPUTERNAME`. Memory from `os.totalmem`, disk from `statfs` of the system volume. RustDesk ID from `rustdesk --get-id` with a 5 s timeout (never the password or enc_id); `null` when RustDesk is missing.
- `🧬️fleet.json` (schema) and `🔣️fleet.json` (registry): per origin the fleet name, declared hardware description, a reference `🔌️power/🔣️plugs.json#/plugs/<origin>` (not a copy) and the expected IPv4 (current roster address; hardware `null` where no evidence exists).
- `🟨️consistency.mjs`/`.d.mts`, `📖️issues.json` (en/de texts): `machineIssuesV1`. Keys: `identity-missing`, `identity-stale` (older than 30 min), `host-name-mismatch` (fix per platform: three `sudo scutil --set ...`, `sudo hostnamectl set-hostname`, `Rename-Computer`; an unset HostName is not a mismatch; without identity the `ready.json` host is compared), `duplicate-host-name`, `outlet-name-mismatch` (fix: JSON-RPC POST of `Switch.SetConfig` to `http://<ip>/rpc`; the GET form returns 500), `outlet-unverified`, `ip-mismatch`, `rustdesk-missing`.
- Coordinator note followed: outlets bound by correlation or calibration only are uncertain (cabling changed); they are reported as `outlet-unverified` without a fix, never as mismatch. The four declared outlets (server, m01, m04, m05) are already renamed.
- `🟨️machines.mjs`, `🧬️machines.json`, `🟨️machines.d.mts`: each row gains `fleetName`, `declared`, `identity` (names, IPs, MACs, model, chip, rustdeskId, atMs) and `issues`. `readMachinesV1` takes `registry`, `bindings` and merges `readers` over the defaults.
- `🟨️identity.mjs <storeRoot> [--publish] [--origin x]` prints (and publishes) this machine's identity.
- UIs: macOS `🍎️macos/Resources.swift` MachinesPane (columns fleet name, host name, IP, RustDesk, issues; tooltip with details and fix commands; double click opens `rustdesk://<id>`; button copies the ID). Windows `🪟️windows/Machines.cs` the same (ListView tooltips, double click, copy button).

## Tests and results

- `🧪️identity.test.ts` + `🧪️identity.json` (language-agnostic command-output fixtures for macOS, Linux, Windows without RustDesk): schema via Ajv, atomic publish, publisher loop, live macOS oracle comparing against `scutil` and `RustDesk --get-id` run directly. 6 passed.
- `🧪️machines.test.ts` + `🧪️machines.json`: joined overview as expected (Ajv-validated), each issue with typed key, en/de text and exact fix, a fully consistent machine has no issue, registry schema, `semio-<origin>` names, existing plug references, unique addresses. 6 passed. `🧪️status.test.ts` still passes (8).
- `repo typecheck`: 0 errors in the touched tests (unrelated pre-existing declaration drift elsewhere). Swift compiled with `xcrun swiftc` (no errors). C# `csharp-check/check.sh`: 0 errors.
- Live: `identity.mjs` on g1-server gives names ComputerName `Ueli’s Mac Studio`, LocalHostName `semio-g1-server`, HostName not set; en0 9c:76:0e:37:7f:b1 / 192.168.178.70 (equals the roster); RustDesk ID 56602207. Published to `origins/g1-server/identity.json`. Its remaining issue is the ComputerName: `sudo scutil --set ComputerName semio-g1-server`.

## Current fleet (store, roster, Shelly inventory)

Only g1-server has published an identity; the others get one when their service runs the new code, until then the RustDesk ID is unknown.

| Origin | Fleet name | Observed host name (ready.json / identity) | IPs (roster) | MAC (roster) | Outlet (Shelly name) | RustDesk ID | Issues |
|---|---|---|---|---|---|---|---|
| g1-m01 | semio-g1-m01 | ueli-workstation-mac-mini-m6-16gb-256gb-01-lan | 192.168.178.77 | c8:80:6d:15:54:60 | semio-g1-m01 | unknown (no identity yet) | identity-missing, host-name-mismatch |
| g1-m02 | semio-g1-m02 | ueli-workstation-mac-mini-m4-16gb-256gb-01-wlan | 192.168.178.80 | 1c:f6:4c:3a:ba:a7 | ueli-workstation-mac-mini-m4-pro-16gb-256gb-01 | unknown (no identity yet) | identity-missing, host-name-mismatch, outlet-unverified |
| g1-m03 | semio-g1-m03 | ueli-workstation-mac-mini-m4-16gb-256gb-03-lan | 192.168.178.83, 192.168.178.84 | d0:11:e5:e3:ee:a2 | ueli-workstation-mac-mini-m4-pro-16gb-256gb-03 | unknown (no identity yet) | identity-missing, host-name-mismatch, outlet-unverified |
| g1-m04 | semio-g1-m04 | ueli-workstation-lin-1 | 192.168.178.76 | 90:30:d6:35:89:40 | semio-g1-m04 | unknown (no identity yet) | identity-missing, host-name-mismatch |
| g1-m05 | semio-g1-m05 | DESKTOP-6NSLEUO | 192.168.178.65 | 3c:9c:0f:81:4c:aa | semio-g1-m05 | unknown (no identity yet) | identity-missing, host-name-mismatch |
| g1-m06 | semio-g1-m06 | ueli-workstation-mac-mini-m4-16gb-256gb-04-wlan | 192.168.178.86 | d0:11:e5:d6:6f:6e | – | unknown (no identity yet) | identity-missing, host-name-mismatch |
| g1-m07 | semio-g1-m07 | ueli-workstation-mac-mini-m4-16gb-256gb-02-lan | 192.168.178.81, 192.168.178.82 | 1c:f6:4c:5c:39:a0 | ueli-workstation-mac-mini-m4-pro-16gb-256gb-02 | unknown (no identity yet) | identity-missing, host-name-mismatch, outlet-unverified |
| g1-m08 | semio-g1-m08 | semio-g1-m08 | 192.168.178.163 | d0:11:e5:d7:c3:36 | – | unknown (no identity yet) | identity-missing |
| g1-m09 | semio-g1-m09 | – | – | – | – | unknown (no identity yet) | identity-missing |
| g1-m10 | semio-g1-m10 | Ueli’s Mac mini / semio-g1-m10 | 192.168.178.143 | d0:11:e5:38:b8:da | ueli-workstation-mac-mini-m4-pro-16gb-256gb-06 | 347185988 | host-name-mismatch, duplicate-host-name, outlet-unverified |
| g1-m11 | semio-g1-m11 | ueli-workstation-mac-mini-m4-16gb-256gb-08-lan | 192.168.178.93 | d0:11:e5:70:61:ca | ueli-workstation-mac-mini-m4-pro-32gb-256gb-13 | unknown (no identity yet) | identity-missing, host-name-mismatch, outlet-unverified |
| g1-m12 | semio-g1-m12 | Ueli’s Mac mini / Uelis-Mac-mini-7 | 192.168.178.91 | 1c:f6:4c:37:f0:74 | ueli-workstation-mac-mini-m4-pro-16gb-256gb-07 | 451307641 | host-name-mismatch, duplicate-host-name, outlet-unverified |
| g1-m13 | semio-g1-m13 | Ueli’s Mac mini / semio-g1-m13 | 192.168.178.184 | d0:11:e5:8b:c8:b2 | ueli-workstation-mac-mini-m4-pro-16gb-256gb-09 | 214789299 | host-name-mismatch, duplicate-host-name, outlet-unverified |
| g1-m14 | semio-g1-m14 | semio-g1-m14 | 192.168.178.188 | d0:11:e5:e0:2d:0a | ueli-workstation-mac-mini-m4-pro-32gb-256gb-15 | unknown (no identity yet) | identity-missing, outlet-unverified |
| g1-m15 | semio-g1-m15 | Ueli’s Mac mini / Uelis-Mac-mini-6 | 192.168.178.195 | d0:11:e5:8c:51:7e | ueli-workstation-mac-mini-m4-pro-16gb-256gb-11 | 58573338 | host-name-mismatch, duplicate-host-name, outlet-unverified |
| g1-m16 | semio-g1-m16 | Ueli’s Mac mini / semio-g1-m16 | 192.168.178.192 | d0:11:e5:7f:b2:c8 | ueli-workstation-mac-mini-m4-pro-16gb-256gb-12 | 103106613 | host-name-mismatch, duplicate-host-name, outlet-unverified |
| g1-m17 | semio-g1-m17 | semio-g1-m17 | 192.168.178.169, 192.168.178.156 | d0:11:e5:3b:14:79 | – | unknown (no identity yet) | identity-missing |
| g1-m18 | semio-g1-m18 | Ueli’s Mac mini / Uelis-Mac-mini-4 | 192.168.178.170 | d0:11:e5:3c:ea:ff | ueli-workstation-mac-mini-m4-pro-32gb-256gb-14 | 409845153 | host-name-mismatch, duplicate-host-name, outlet-unverified |
| g1-m19 | semio-g1-m19 | Uelis-Mac-mini | – | – | – | unknown (no identity yet) | identity-missing, host-name-mismatch, duplicate-host-name |
| g1-m20 | semio-g1-m20 | Uelis-Mac-mini | 192.168.178.128, 192.168.178.134 | d0:11:e5:3a:31:35 | ueli-workstation-mac-mini-m4-pro-32gb-256gb-16 | unknown (no identity yet) | identity-missing, host-name-mismatch, duplicate-host-name, outlet-unverified |
| g1-server | semio-g1-server | Ueli’s Mac Studio / semio-g1-server | 192.168.178.70 | 9c:76:0e:37:7f:b1 | semio-g1-server | 56602207 | host-name-mismatch |
