# Unattended RustDesk Remote Access on SteamOS: 2026-12-20

Machine: `ueli-workstation-lin-1` (Steam Machine "Fremont"; SteamOS holo; Plasma 6.7.3 Wayland; xdg-desktop-portal 1.22.1; xdg-desktop-portal-kde 6.7.3). RustDesk 1.5.5 runs as a system Flatpak `com.rustdesk.RustDesk` against the self-hosted server at 192.168.178.32.

## Root Cause

- On Wayland, RustDesk captures the screen and injects input through `org.freedesktop.portal.RemoteDesktop`, using CreateSession, SelectDevices, SelectSources and Start. Without a grant, KDE's portal shows the "share screen / control input" dialog for every session. That needs someone in front of the machine.
- xdg-desktop-portal-kde has a pre-authorization ("MegaAuth"). If the permission store holds `kde-authorized / remote-desktop / <app-id> = yes`, `Start` grants the streams and input with no dialog. KDE's own `org.kde.krdpserver` was already authorized this way. RustDesk was not.
- The leftover system unit `/etc/systemd/system/rustdesk.service` comes from an earlier native install. It starts `/usr/bin/rustdesk`, which a SteamOS update removed (the read-only `/usr` image is replaced on every update). It fails at every boot with `203/EXEC`. Native installs in `/usr` do not survive SteamOS updates; the Flatpak in `/var` does.
- RustDesk was not autostarted. It had been launched by hand.

## Changes (all under `/home/deck`, which SteamOS updates never touch)

| What | Where | Effect |
|---|---|---|
| Portal pre-authorization | `flatpak permission-set kde-authorized remote-desktop com.rustdesk.RustDesk yes` (stored in `~/.local/share/flatpak/db/kde-authorized`) | No screen-selection or input dialog |
| Managed RustDesk | `~/.config/systemd/user/rustdesk.service`, enabled under `graphical-session.target` | Starts at login and restarts 5 s after any exit (`Restart=always`, no start limit). `ExecStartPre` sets the permission again at every start, so it repairs itself if the permission store is reset |
| No screen lock | `~/.config/kscreenlockerrc`: `Autolock=false`, `LockOnResume=false` | Remote sessions never land on a lock screen |
| No dim, display-off or suspend on AC | `~/.config/powerdevilrc` `[AC]`: `DimDisplayWhenIdle=false`, `TurnOffDisplayWhenIdle=false`, `LockBeforeTurnOffDisplay=false`, `AutoSuspendAction=0` | The machine stays awake and its output stays live for capture |

SteamOS ships some of these values in `/etc/xdg`. The user files set them explicitly anyway, so a later image default cannot override them. `kwriteconfig6` drops values that equal the cascaded defaults, so the files were written directly.

## Already Correct (verified, unchanged)

- Persistent desktop autologin: `steamosctl get-default-login-mode` = `desktop`, default session `plasma.desktop`, `/etc/sddm.conf.d/zz-holo-autologin.conf` (`/etc` is a persistent overlay on SteamOS).
- RustDesk options: `verification-method = use-permanent-password`, `approve-mode = password`, permanent password set. There is no click-to-accept on the RustDesk side.
- Wi-Fi `Fritzmitz_5G` is a system connection (no user permissions, PSK stored by the system) with autoconnect. It comes up before login.
- logind: `HandlePowerKey=ignore`, no idle action.
- Self-hosted rendezvous ports 21115 to 21117 are reachable. RustDesk holds its UDP registration socket.
- The fleet-mesh sidecar (`semio-fleet-mesh.service`, port 22977) gives a second remote channel for recovery.

## Verification

`portal-probe.py` replays RustDesk's exact portal handshake, including `persist_mode=2` on SelectDevices. It runs inside a systemd scope named `app-com.rustdesk.RustDesk-*`, so the portal attributes it to RustDesk's app id.

- With the grant: `Start` returned `streams [(node, 1422x800 monitor)]`, `devices: 3` (keyboard and pointer), and a restore token. No dialog. `RESULT: UNATTENDED OK`.
- Control, with the grant removed: `Start` timed out waiting on the dialog. `RESULT: TIMEOUT`. The grant was then restored. This shows the grant is what removes the dialog.
- The probe's own restore token was removed from the `remote-desktop` table afterwards.
- Service: running under `rustdesk.service`. After `kill -9` it was back within 5 s (`NRestarts=1`).

Rerun the check at any time, also remotely through the mesh:

```sh
systemd-run --user --scope --unit=app-com.rustdesk.RustDesk-probe$RANDOM python3 portal-probe.py
```

## Remaining Risks and Recovery

- **Root-only cleanup, needs the `deck` sudo password:** `sudo systemctl disable --now rustdesk.service && sudo rm /etc/systemd/system/rustdesk.service`. The failing unit is harmless but noisy. It does not conflict with the user unit.
- **Game Mode:** Remote access is set up for Desktop Mode. If the machine is switched to Game Mode (for example with "Return to Gaming Mode"), recover over the mesh with `steamosctl switch-to-desktop-mode`. Persistent desktop mode stays the default after reboots and updates.
- **Display:** Capture on Wayland needs a connected output. Keep the HDMI display connected, or fit an HDMI dummy plug if the screen may be switched off at the wall or unplugged.
- **Plasma upgrades:** If a future xdg-desktop-portal-kde changes the `kde-authorized` semantics, `portal-probe.py` will show it (`TIMEOUT`). The user unit and settings stay in place either way.
- **End-to-end check from a client:** Connect once from another machine with the permanent password. No dialog should appear on the Steam Machine.
