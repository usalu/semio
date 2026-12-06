# Dashboard daemon workspace retirement

## Reproduction

The detached daemon held a workspace lock after its checkout disappeared. Its shutdown also removed PID, endpoint, socket and runtime lock names by path after replacement. Eight historical instances previously blocked a normal ticket volume detach. The reported instances were inspected and retired separately. [Historical process receipt](🗑️generated/routes/deleted-dashboard-daemons.json)

The headless test launches real standalone daemons in independent temporary roots. Python uses native filesystem metadata, Unix sockets and independent binary frame encoding to verify directory and transport identity. A genuine child in a dashboard PTY acknowledges Ctrl+C by printing its final line and exiting. The successor race stops only the test-owned predecessor, renames its root, replaces its private runtime names and starts a second real daemon before resuming the predecessor.

| Physical case | Frozen predecessor result |
| --- | --- |
| Ordinary shutdown of an intact checkout | Owned PID, endpoint, socket and runtime lock all removed |
| Root removed | Daemon and socket survived 2.5 seconds |
| Root removed during active task | No stopping, exited or shutdown event after 6 seconds. Child remained alive |
| Root unavailable and then deleted | Daemon survived permission loss and remained after deletion |
| Same pathname now names a different directory | Predecessor and socket survived 2.5 seconds |
| Replacement daemon starts before old cleanup | Old exit removed successor's records while successor process remained alive |

Frozen predecessor SHA-256 `df95b37167b91d30066ec1fc5bc14d270930b62b41de76c69ebe3b453f5e4308`. [Independent case driver](verify-dashboard-workspace-retirement.py) · [Neutral decisions and physical cases](dashboard-daemon-workspace-cases.json) · [Extended baseline](🗑️generated/routes/dashboard-workspace-retirement-red-extended.log)

## Verification state

The staged Rust lease passed all five neutral observation sequences with pinned rustc and the existing framework filesystem crate. The independent Python oracle matched each neutral expected result. The ten production materials landed after the independent a0b748869965 release cut. Locked offline macOS Cargo metadata resolved the exact workspace edge. The strict physical source audit passed all 380 first-party units on macOS ARM64, Linux ARM64 musl and Windows AMD64 MSVC. The wire package used 178,898 source bytes and the daemon package used 147,436 under the 262,144-byte bounds. [Locked source audits](🗑️generated/dashboard-workspace-envelope)

The reused filesystem owner’s physical test passed. It refuses to delete a substituted file and can retire the exact predecessor through its anchored directory. [Filesystem law](🗑️generated/routes/dashboard-workspace-anchored-retirement.log)

The exact authored lease module compiled against the pinned filesystem and serde artifacts and passed both its five-sequence Rust test and the live APFS ownership check. Ordinary cleanup removed its own PID record, physical replacement triggered the observer, and stale cleanup retained the successor's identically spelled PID record. The focused compiler peaked at 151,633,920 resident bytes. [Exact current lease proof](🗑️generated/routes/dashboard-workspace-current-lease.log)

The normal 1,024 MiB full Rust test was withdrawn after verifying that it had not started Cargo and the general lane still had 756 MiB available. The narrower 704 MiB run admitted and exposed 37 missing transitive archives in the retained debug profile. The attempt stopped during dependency loading. Its preflight now refuses an incomplete transitive cache. A second recovery found all but one archive by name in retained profiles, rebuilt the missing readiness leaf, and stopped when Rust rejected an archive with a different embedded crate hash. The integration now shares a single normal CLI Cargo build to regenerate the authentic closure. Its dashboard library will be linked through the authored standalone dashboard entrypoint for the headless qualification. [Withdrawal](🗑️generated/routes/dashboard-workspace-full-withdrawn.json) · [Narrow attempt](🗑️generated/routes/dashboard-workspace-native.log) · [Recovered archive attempt](🗑️generated/routes/dashboard-workspace-recovered-gate.log) · [Rust archive-identity rejection](🗑️generated/routes/dashboard-workspace-terminal-locator.log) [Material roster](dashboard-workspace-retirement-materials.txt)

The managed a0b74 compiler output exposes a complete alternative closure. The broker filenames differ from canonical Rust archive names, so the inventory decodes embedded crate identity from each metadata artifact before linking. All 158 selected identities were observed, and the compiler loaded the real terminal crate. The authored transport then compiled through code generation. Its first link encountered the current Apple linker's older LLVM reader and its second link encountered the newest SDK's unsupported arm64e.x1 TAPI spelling. The installed macOS 26 SDK provides the same system interfaces with the earlier TAPI format. [Authenticated archive inventory](🗑️generated/routes/dashboard-release-closure.json) · [Metadata load](🗑️generated/routes/dashboard-release-closure-probe.log)

The pinned LLVM linker and installed macOS 26 SDK then passed the actual Unix transport check. An original listener removed its own records, a rebound successor retained its endpoint, socket and runtime lock identities through predecessor cleanup, and a real peer connected to the successor. This scoped check used 189,333,504 resident bytes. [Transport runtime proof](🗑️generated/routes/dashboard-release-transport-sdk26.log)

The exact changed wire, labels and daemon libraries compiled against that identity-verified closure. The largest of the three compiler processes used 355,713,024 resident bytes. The daemon library has SHA-256 `0c096ba2a203f1c59f891e07b2b3b3e39ff826b1dd3e7e3f44f4e9a2bd843a6c`. The final scoped executable link remains gated by actual free memory, and the shared normal CLI build has not yet started. The six baseline controls are ready to run against the resulting executable. [Compiled libraries](🗑️generated/routes/dashboard-release-lifecycle-final.log) · [Link-only retry](🗑️generated/routes/dashboard-release-lifecycle-link-only.log) · [Common build admission](🗑️generated/routes/live-status-dashboard-cli-admission.log)

## Renamed checkout endpoint

[Endpoint custody report](dashboard-daemon-endpoint-custody.md)

The follow-on headless case moved a checkout, started a genuine successor at the original path and ran status against both roots. The frozen predecessor reported the unrelated successor PID from the moved root in English and German. The standalone receipt schema and its independent Ajv and scope oracle passed nine cases. [Endpoint red run](🗑️generated/routes/dashboard-endpoint-custody-red.log) · [Independent validator](verify-dashboard-endpoint-schema.mjs)

## Integrated physical macOS verification

The standalone production entrypoint linked against the Cargo-fingerprinted dashboard library from the shared CLI build. The admitted 768 MiB link took 1.79 seconds at 540,065,792 bytes peak RSS. The executable SHA-256 was `6c62e50398706494ebf94149fd0e07812c738102179b75b4456af10065016c7d`.

All six physical controls passed. Normal shutdown removed its own markers. Removing a checkout retired the daemon and socket in 1,282 ms. Removal during a real Python PTY task delivered final output and the stopping, exited, and shutdown events, reaped the child, and retired the socket in 938 ms. An inaccessible checkout kept its daemon until actual deletion. Directory replacement retired the predecessor in 512 ms. Cleanup left all four successor allocations intact and its process alive.

Machine evidence is in the ticket generated directory under `routes/dashboard-standalone-integrated.log` and `routes/dashboard-workspace-retirement-integrated.log`. The latter exited 0.
