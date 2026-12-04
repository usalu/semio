# Warm Rust Launch and Windows Resident Transport

## Script, Workspace and Build Launch

The native frontend uses the authored launcher registry to select a pinned Bun distribution. It verifies the real runtime receipt and the attached workspace generation's Source binding. It compares all live workspace policy files against the bytes read at compile time. The compiler extracts the compact namespace receipt schema from the same bytes. Warm startup reads the physical policy files and parses only the compact schema and the actual binding receipt.

The frontend maps leading script options into Bun's arguments and preserves all arguments after a script. It prepends the runtime and canonical frontend directories to PATH and applies the runtime's fixed environment. It uses the registry's workspace script and prefix for the OS MCP route and the build door for attached non-resident builds. Resident forwarding handles eligible requests before local warm startup. A cold runtime, an unattached generation, an unmanaged root or a changed policy goes to the existing provisioner. Windows prefers the per-user Bun cache so a running Bun image does not lock the mounted tools partition.

Unix execution replaces the launcher, preserving the PID and terminal. The build door's existing run-record hook captures output and settles the same run. Windows assigns the child to a Job Object during process creation, shares an existing console, and captures build output in the parent when there is a record. The child can start intentional detached services. MCP cancellation uses the shared Job Object without allowing the child tree to break away. [Win32 process attributes](https://learn.microsoft.com/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute)

## Windows Resident Transport

The client derives the named pipe with owner -1 from the canonical checkout spelling and opens it with identification-only security quality of service. It compares the serving process's account SID with its own before loading any profile key. Named-pipe contention waits for up to 250 ms. Overlapped reads return to the shared frame loop after at most 100 ms of inactivity, so a console interrupt can send a cancellation frame. The transport retains each buffer until Windows settles its I/O. It uses the Windows system RNG for capability nonces. [Named pipe client](https://learn.microsoft.com/windows/win32/ipc/named-pipe-client) · [Server process identity](https://learn.microsoft.com/windows/win32/api/winbase/nf-winbase-getnamedpipeserverprocessid) · [Overlapped pipe I/O](https://learn.microsoft.com/windows/win32/ipc/synchronous-and-overlapped-input-and-output)

## Verification

- Shared Go launch argument and managed/detached generation fixtures were exercised in native Rust. The additional schema and Bun subprocess tests checked Unicode, embedded spaces and quotes, a symlinked executable, stdin, environment, exact exit code, the OS MCP help entry, cold fallback to the physical Go sibling, and the build run record.
- An isolated Rust gate bundled the TypeScript probe through a pinned Bun build tool and then executed the resulting 530-byte artifact. The run finished with exit 0 and its output matched the build's stdout. The separate project graph operation waited behind the sole slice worker in both fresh and current modes. SIGINT released the current-mode request and finalized its run with exit 130.
- Three Windows endpoint vectors agree with Python's SHA-256 and Windows path implementation and with Node's equivalent APIs. The Windows-only Rust cases exercise an actual named pipe's server SID, a read timeout and subsequent read recovery, binary round trips and rejection of a regular file as a transport. This host is macOS ARM64. Windows checks here compile the platform-specific code.

## Timing

The macOS prototype was staged without a sibling executable and with the stage-zero data directory disabled. Across 17 alternating warm runs per command and implementation, the script probe took 20.62 ms with Rust and 24.65 ms with Go. Workspace MCP help took 64.10 ms with Rust and 63.26 ms with Go.

## Cold Runtime Provisioning

A Windows launch with an empty user cache can adopt the tools-partition executable after verifying its receipt's pinned archive and executable SHA-256. It preserves the tools-partition copy and publishes the executable and receipt as one staged directory. Four concurrent Rust publishers converged on one verified directory. The receipt vectors cover legacy receipts without an executable digest, changed payloads, wrong sizes and archive pins, and cancellation after copying starts. The host test also adopted the actual pinned Bun executable and ran it.

A cold launch on each platform can read the pinned ZIP from the existing repository fleet store. Rust checks the archive's byte length and SHA-256, decodes only the exact registry member with the first-party ZIP decoder, bounds extracted bytes, runs the configured version probe, and writes the toolchain receipt before publishing the installation. Cancellation stops publication and leaves the destination unmodified. A verified fleet archive gets a separate decompression deadline after the existing twenty-second store-read deadline. A cold workspace receives this verified runtime before the fallback prepares its package namespace. Explicit mirrors, unavailable fleet copies, and initial HTTPS downloads still use the existing Go provisioner.

Python's ZIP implementation supplied the neutral archive fixture. The Rust host test provisioned the actual 25,377,591-byte Bun release ZIP from the configured fleet store in a ticket-local empty cache and ran the extracted executable. This debug-host test took about 17 seconds. The Windows acquisition route cross-compiles on this host. Windows runtime and pipe kernel behavior require a Windows host to execute their compiled tests.

The ticket's [cold-runtime process harness](📜️verify-cold-runtime.py) exercised the standalone CLI with both Go fallback paths disabled. The first call retrieved the real pinned fleet ZIP, published the executable and verified receipt, and reached the separate workspace setup boundary. The second call reused the exact published runtime. Independent SHA-256 verification matched the executable receipt, and the published runtime reported 1.4.2.

Final focused verification passed nine Rust tests and seven Bun tests with 45 assertions. The native CLI built on macOS and passed the Windows GNU and Linux GNU cross-checks. The Windows pipe test source also passed the Windows-target test compile.
