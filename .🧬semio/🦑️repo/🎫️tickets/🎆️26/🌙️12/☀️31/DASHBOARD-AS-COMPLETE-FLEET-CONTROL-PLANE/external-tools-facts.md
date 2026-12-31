# External tools: what was confirmed at the source (2026-12-31)

| | herdr | pi |
| --- | --- | --- |
| What it is | terminal multiplexer for coding agents, background server | terminal coding agent |
| Official repository | https://github.com/herdrdev/herdr (`ogulcancelik/herdr` resolves to it) | https://github.com/earendil-works/pi |
| Licence | Apache-2.0 | MIT |
| Pinned version | v0.9.5, 2026-10-14 | v1.12.0, 2026-12-25 |
| Driven by | local socket API, JSON schema shipped with the release | `pi --mode rpc`, JSON lines on stdin and stdout |
| macOS arm64, x64 | yes, yes | yes, yes |
| Linux arm64, x64 | yes, yes | yes, yes |
| Windows x64, arm64 | yes, **no build** | yes, yes |

Older pages and forks call herdr AGPL. The LICENSE and README of the official repository say Apache-2.0.

## SHA-256 as GitHub publishes them for the release files

| File | SHA-256 |
| --- | --- |
| herdr-macos-aarch64 | fb77c2232a05a8035421382c894392f4174e4e38a18e48af3dd0290157c3a7e2 |
| herdr-macos-x86_64 | 5fb0a908ec7f6745e3e245738b06bfad56c46391c391ab3c0955fbead01f1369 |
| herdr-linux-aarch64 | 17d7536f2da50859523680ef279dffcac8e4a235f4e46fe8da6c2ec44141897c |
| herdr-linux-x86_64 | 14d9e8bc8b4a9e0118d77c32266f76d461f09b40342eb23752960bd89f59929d |
| herdr-windows-x86_64.zip | d2c6c9c971c43a0bfdde8c692a9a1a7a45c3e4807cd01ae45662b4734fac1cbf |
| pi-darwin-arm64.tar.gz | fbf4a8baf545d3f020c75f69bc4a4222ccad5c30a526c17d54716d7c7069f208 |
| pi-darwin-x64.tar.gz | 9f80ba641a765dbc97279397f41b635e0a2888094fca70031c132852756e6bcb |
| pi-linux-arm64.tar.gz | 5c3c02ebf6df79153b7dba9642b57f42868e00bc6439f43c258b80bb6ac270b7 |
| pi-linux-x64.tar.gz | 993e539ef8b49a0b90e6ea2bf343521af1f340917e4bbeef66c30b71711a0966 |
| pi-windows-arm64.zip | db7358c9f332f7e722cc9fc5a28c399e9943cecac97562cb0a96e956890a29c1 |
| pi-windows-x64.zip | e5a6085dabaeb534bf3893efab2976c56513dc14b61434e8e70c62af624950ee |

## Behaviour that shapes the neutral interfaces

- herdr knows the states idle, working, blocked, done, unknown. `done` means idle and not yet looked at, it does not prove success.
- herdr agent names are unique among live agents of one server and vanish when the agent ends; pane ids change when a pane moves. A neutral session id must be ours.
- After a timeout input may have been delivered. A send must report "unknown" then, never retry by itself.
- herdr reads return terminal snapshots, not a byte stream. A neutral stream carries screen snapshots with a sequence number.
- pi answers a prompt when it is accepted, not when it is finished. Only `agent_settled` says that nothing more follows.
- pi splits records at LF only. Its stdout must be read all the time or it stalls.
- pi queues while busy and needs `steer` or `follow_up` then. `clear_queue` before `abort`, or queued messages still run.

## Tried with the real programs (hub, scratch, 31 December)
- **herdr starts an agent by its name in the shell.** With another `pi` first on the PATH of the person's shell, `agent.start` ran the wrong program and answered `agent_started`. We start by exact path and compare the running program. Probe: `herdr-agent-probe.py`.
- Started by exact path, pi is recognised as an agent, idle after 4.3 s, takes a prompt, and its pane ends with it.
- herdr gives no exit code. Its server survives the end of the process group that started it.
- Without `XDG_CONFIG_HOME` herdr writes into the person's own configuration folder.
- pi without a sign-in refuses a task ("No API key found"); in the terminal it shows the same as text while its state stays idle.
- pi does not run a folder's extensions with `--no-approve`, also not when the folder was trusted before.

## Checked again at the source, 31 December, 14:50
Asked GitHub for both releases by program. For all 11 files the digest and the size agree between GitHub and the pin file of `dashboard-tools-all`, and the digest also with the table above. Nothing was downloaded. This shows that the files are the ones published there, not that they are free of harm.
