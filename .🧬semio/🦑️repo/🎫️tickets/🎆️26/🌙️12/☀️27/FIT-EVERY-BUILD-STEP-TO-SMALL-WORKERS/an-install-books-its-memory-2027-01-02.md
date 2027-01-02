# 🎟️ An install books its memory again (2 January 2027, 05:55)

Record of the stage `an-install-books-its-memory-again-stage`, sum 0497d29e1c9091c43bf207f7d42c80468cacfdb8a5c846a6ea12a696a8f2a682, 2 files. It replaces 7cc4a3ae….

## The fault
`repo dependencies ensure` takes its installer from `🚀️bootstrap/🟦️.ts` under the name `capacityBuildEnvironmentInstallerV1`. The commit of 17 December removed that function and kept the call. The name is `undefined` at run time (shown), so the plain installer runs: no booking, nothing the gate or the guard could see.

## Inside a command that already holds a booking
| Case (test, private gate, 2,500 MB free) | What happens |
|---|---|
| The parent is a build that holds most of the room | runs at once under the parent's booking; no second booking, nobody in the queue |
| The parent is a small check | the same; the install may then use more than its parent booked |
| The booking named in the environment no longer exists | the install asks for its own |

**Known and accepted (coordinating session, 2 January):** under a small parent the install uses more than was booked. How much an install really takes, from the published timings of the readiness role (`dependencies sync --all`, 66 runs of a minute or more that ended well): median 1,809 MB, the largest 3,559 MB. The booking is 3,584 MB, at least 2,304.

It never waits for its own parent. That the child process gets the parent's booking was shown with the real function that prepares its environment (`provisionEnvironmentV1`).

## Who starts an install without being asked to
| Who | How | If the install waits |
|---|---|---|
| A command that needs the dependencies (`🎛️commands/🗂️registry/🥾️provision`) | `dependencies ensure` as a child, with the parent's booking | no time limit in that step; the lines of the gate say why it waits; Ctrl-C ends it |
| The type check, when its compiler is missing | through the same step | the same |
| The tool server of an AI app at its start (`repo dev mcp stdio os`) | like any command that needs the dependencies (first row), only when `node_modules` or the Python environment is missing | see below |
| The native release command (`🚀️release/🦀️.rs`) | as a child, only when `node_modules` is missing | I saw no time limit |
| The readiness role at the start of a Mac | **not concerned:** it runs `dependencies sync --all`, which is booked as before | knows the gate's waiting lines and does not take them for a standstill |
| The doctor | only names the command; I found no place that runs it | - |
| The healer, the sync | nothing found in their sources | - |

All read in the source, unless marked as shown.

## Tests
6 of 6. With live's text all 6 red. With an installer that does not ask, 3 red. Not run: types (my check ran out of memory), would-promote, a real installation.

## Does an AI app lose its tool server while the install waits? (read 06:05, not tried)
- **No, the first request is answered at once.** The apps start `repo …`, and a small front process answers `initialize` itself; the real server starts behind it (`🔌️mcp/🛡️front`, its README and its tests).
- **A call to a tool** meanwhile waits up to 120 s with signs of progress. Then it gets a typed error, in English and German, with the last words of the server behind. The front goes on, and the tools work as soon as the server is up.
- **The list of tools** comes from the last healthy start, when there is one.

## The first start of a Mac without a stored list (tried 09:25 on the hub with the installed program)
I used a client name without a stored list and held my own server process back for 5 seconds.

| Wait of the front | What the app got |
|---|---|
| 1 s (shortened) | an error after 1.1 s; the server was ready at 5.0 s; **no notice** until the trial ended at 14 s. Asked again, it answered with 64 tools |
| 30 s (control) | 64 tools after 5.1 s |
| nothing held back | 64 tools after 0.1 s |

- **A gap, but a rare one:** only if the first start takes longer than 120 s. Then the app has no tools until it asks again by itself.
- **Does the error name the cause?** Yes when the server has crashed: it carries the server's last words. No while the server is alive and waits, for memory for example.
- **Not tried:** a real AI app, and a server that really waits for memory.

## What follows
- **Front, with the next native program:** `the-tool-list-follows-a-late-first-start-with-the-next-native-stage` (04b9b54a…). The app is told when the tools are there, and progress and error carry the last line of the waiting server. With a test; **never compiled**.
- **`🛠️dev/mcp-dependencies.ts` goes:** `the-unused-tool-server-installer-goes-stage` (2fd041cd…). I found no caller in the folders of the commands, the installation, the tool server and the command line, and the front does its job.
