# Windows Dashboard and Repo Verification

The checkout's signed execution endpoint advertised execution. The signed `win32-x64` eligible set was empty. The observed Windows origin `g1-m05` was working in dependencies on attempt 199. Its readiness was 59 seconds old and its prior 12-hour window showed zero successes, two failures and two timeouts. The host had no discoverable Windows VM runner, configured Windows guest, or Wine/CrossOver runtime. No remote action was submitted and no machine or runner was provisioned. [Signed readiness snapshot](🗑️generated/dashboard-windows-signed-current-final.jsonl)

The local cross-link uses pinned Rust with `x86_64-pc-windows-gnullvm`. The existing linker fetch verified the project’s LLVM-MinGW 20261202 universal macOS distribution against the authored SHA-256 `cbf33e0d169989c45f250c01e22f6db85471def1c53474a9b408419de2f2e4fa`. The files live in the ticket’s generated directory. The first 3,072 MiB admission reached current dashboard and CLI sources, then stopped at a concurrent bounded JSON helper export in the fleet worker-report dependency. The re-exports were present on a fresh checkout read and the same bounded build was retried. [Official LLVM-MinGW release](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261202) · [Admitted build](🗑️generated/dashboard-windows-current-pe-resume-gate.log)

The current production Windows PTY method passed all four controlled wait/exit observations on the host. A signaled 259 remains an exit value; an unsignaled 259 stays running; Win32 Ctrl+C becomes 130; and normal exit 0 remains unchanged. The controlled teardown test verified that returning from `finish` does not wait on output drainage and that an absent waiter leaves console ownership intact. These are native macOS model checks of exact Windows source with controlled Win32 calls. Windows kernel execution, actual ConPTY input and output, cancellation, and native process start/reattach remain unverified. [Host oracle](🗑️generated/dashboard-windows-current-console-oracle.log)

## Linked executable verification

The second admitted traversal completed the two current Rust production Windows binaries in 86 seconds. The independent 52-case PTY test driver also linked. Baseline GNU-LLVM artifacts imported the toolchain's `libunwind.dll`. Adding a static linker flag alone preserved that import. Scoped `-C target-feature=+crt-static` selected the static unwind archive before the linker switched to OS imports. The final three `x86_64-pc-windows-gnullvm` console PE32+ artifacts import Windows API and Windows UCRT modules only, with no toolchain DLL beside them. This is a private qualification build and makes no product source or installation changes.

| Artifact | SHA-256 | Named imports |
| --- | --- | ---: |
| Standalone dashboard | `e8f508ef9b7c98e2c3ee64c29fa2701631a78272248c4935934e237829263372` | 206 |
| Integrated Repo gate | `9195a0f55753ac7876275ede65c2989d220cb3b2a3764c73e655abd14324ef4a` | 240 |
| PTY test driver | `8fa824c60c37b6f42c75b3179afe72f0eb51f8b77bbd3382d53a0e1a1dd3c269` | 186 |

The raw PE parser and LLVM agreed on AMD64 architecture, console subsystem, exact imported DLL and named symbol sets, and a `0x1250` entry RVA. LLVM’s symbol reader confirmed that the executable entry maps to `mainCRTStartup` and that both products have defined code for dashboard `run_selected` and `from_host_launch`. The integrated frontend has defined code for `test_file_plan::try_run`. Both products import the actual ConPTY create, resize, and close functions, Windows process creation and exit APIs. The 52-case driver contains the native Test File preview and cancel/reattach journeys. [Verifier](verify-dashboard-windows-pe.py) · [Final PE inspection](🗑️generated/dashboard-windows-current-static-crt-pe.jsonl)

The later signed readiness check still found no eligible Windows worker. `g1-m05` was working in dependencies on attempt 199 with a 41-second-old readiness record. No Windows kernel, compatibility runtime, or Windows PTY journey was executed. [Readiness after links](🗑️generated/dashboard-windows-signed-after-pe.jsonl)

## 6 December executable availability

The authenticated fleet query and the public execution scheduler found zero eligible Windows workers. The endpoint advertised execution and the local submit signer was available. The only observed Windows origin, `g1-m05`, was silent at workspace registration attempt four. Its latest readiness record was 378 seconds old. Its prior 12-hour window showed zero successes, two failures, eight stalls and two timeouts. [Signed fleet observations](🗑️generated/routes/dashboard-windows-runtime-0610.jsonl) · [Public scheduler status](🗑️generated/routes/dashboard-windows-0610-scheduler.json)

The Apple Silicon host had no discoverable Windows system image in the audited VM locations, no configured Windows hypervisor or guest, and no active VM process when surveyed. The sole retained virtualizer has an existing Linux ARM64 boot image. Native Windows ConPTY execution remains pending a bootable Windows guest or an eligible enrolled worker. [Local audit](🗑️generated/routes/dashboard-windows-runtime-availability-0610.json) · [Reproducible inventory](verify-windows-runtime-available.py) · [Linux public runtime evidence](dashboard-entry-release-qualification.md)

## Scheduler registration without signed readiness

Between 06:34 and 06:41 UTC on 6 December, the scheduler began listing `g1-m05` with checkout tests enabled, 16 slots and zero running actions. Its own signed readiness remained `working` at the final workspace stage with fresh heartbeats. No observation listed an eligible Windows checkout worker. The prepared headless ConPTY route checked eligibility first and returned `not-ready` before reading or uploading the test binaries. The retained standalone, Repo and PTY driver are ready for a worker that reaches signed readiness. [06:34 signed observations](🗑️generated/routes/dashboard-windows-runtime-0634.jsonl) · [06:40 signed observations](🗑️generated/routes/dashboard-windows-runtime-0640.jsonl) · [Checkout gate reply](🗑️generated/routes/dashboard-rust-conpty-dispatch.jsonl) · [ConPTY checkout test](native-conpty-probe.test.ts)

At 06:43:53 UTC the scheduler again listed no Windows workers. The signed `g1-m05` heartbeat was two seconds old and still reported the workspace stage as `working`. [Latest readiness](🗑️generated/routes/dashboard-windows-runtime-0644.jsonl)

The later 06:53 UTC scheduler refresh listed the Windows worker again. Signed checkout readiness still reported `working` and returned zero eligible Windows workers. [06:53 readiness](🗑️generated/routes/dashboard-windows-runtime-0653.jsonl)

The 06:56 UTC refresh again showed 16 idle scheduler slots on `g1-m05`, with signed enrollment still at `working` and zero eligible Windows checkout executors. [06:56 readiness](🗑️generated/routes/dashboard-windows-runtime-0656.jsonl)

### December 6 worker availability at 07:05 UTC

The signed scheduler reported 16 free Windows checkout-test slots for `g1-m05`. Fleet readiness still showed the worker in the workspace stage of attempt four, with no eligible Windows worker. The prepared ConPTY bundle remained local. The gated availability read is recorded as `🗑️generated/routes/dashboard-windows-runtime-0705.jsonl`.

The 07:08:27 UTC refresh showed the same scheduler capacity and workspace-stage fleet readiness, with zero eligible Windows workers. The result is recorded in `🗑️generated/routes/dashboard-windows-runtime-0709.jsonl`.

### Hermetic command admission at 07:14 UTC

The repository scheduler identifies the Windows worker as `isolated-root` with no command confinement and unenforced network. Its advertised command capability is `wasm-opt`. Repository command actions require a confining sandbox and no network, so this route cannot run the retained ConPTY executables. The checkout-test client has a separate owner-enforced fleet readiness check before uploading any inputs. The worker capability receipt is `🗑️generated/routes/dashboard-windows-sandbox.json`.

The 07:14:52 UTC signed refresh still found zero eligible Windows checkout workers. The new receipt is `🗑️generated/routes/dashboard-windows-runtime-0715.jsonl`.
