# Worker Status and Foreground Console Investigation

## What takes focus

On G1-M05, the foreground Windows Terminal switches line up with authenticated inbound mesh commands. The trace recorded a new Terminal window at 21:05:54.472 UTC, followed by G1-M15's successful `status` at 21:05:54.556 UTC. A local authenticated probe reproduced it. At 21:08:20.297 UTC Windows Terminal took focus immediately before G1-M14's inbound `ping` at 21:08:20.340 UTC. G1-M17 reproduced the same sequence two seconds later.

The no-admin SSH listener was installed as an interactive user task. The Windows OpenSSH implementation detaches its per-connection executables from the listener's console, and its non-PTY execution path can create the default command shell from that detached process. Hiding the listener, starting it on another desktop and supplying a headless pseudoconsole did not prevent the session windows in the trace. A separate window station and an S4U diagnostic task both returned Access Denied under this user's limited token. S4U also has network access restrictions that matter when the mesh uses the replica store. The SSH task was restored to its original configuration and TCP 22977 resumed listening. The replica and build agent were left running.

[OpenSSH Windows spawn implementation](https://raw.githubusercontent.com/PowerShell/openssh-portable/latestw_all/contrib/win32/win32compat/w32fd.c) · [OpenSSH Windows non-PTY execution](https://raw.githubusercontent.com/PowerShell/openssh-portable/latestw_all/contrib/win32/win32compat/w32-doexec.c) · [Windows Task Scheduler logon types](https://learn.microsoft.com/en-us/windows/win32/api/taskschd/ne-taskschd-task_logon_type)

The replica boot code also had four helper launches without the Windows hidden-window flag. Those launches now request a hidden window in the shared source. The boot self-test passed. The installed boot version is 45 and the local source tested as version 44, so the installed boot files were not replaced with the older version.

## Worker status

The Windows status icon is installed as the limited per-user `semio-fleet-worker-status` task and starts at sign-in. Double-clicking it or choosing **Open activity** shows the local worker's replica heartbeat, build-agent heartbeat and incoming fleet SSH command history. The history shows the requesting machine, allowed command name, local time and outcome. The window opens on request. The status application reads the existing audit files and leaves their persisted history in place.

The shared gate now records schema-validated command-start information and gives the corresponding audit outcome the same identifier. The Windows view projects active, completed and interrupted operations from those two records. The schema and gate integration passed under Bun with Ajv, and the same projection fixture passed in the installed Windows application. The installed gate on this machine is version 11 and the local source tested as version 9, so the running gate still provides completed history only. It was not overwritten with older code.

The activity screen covers this worker's inbound SSH gate. Fleet-wide build command history and macOS and Linux status icons are pending.

## Remaining workstation decision

The popup fix needs a non-interactive SSH launch that survives the same authenticated peer probe while preserving the fleet gate, the worker identity and required store access. A Windows service needs administrator approval and verification on this host. Temporarily pausing only incoming mesh SSH would stop the reproduced trigger while preserving the replica and build agent, but peers would lose the SSH gate while the task is paused.
