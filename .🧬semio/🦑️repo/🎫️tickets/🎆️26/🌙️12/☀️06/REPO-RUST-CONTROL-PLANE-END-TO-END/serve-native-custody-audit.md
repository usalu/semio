# Serve Native Custody Audit

Smallest complete next cut: `serve wait`, reusing the Rust journal projection and language rendering in `🏗️build/🛰️serve/⌨️command/🦀️.rs`. The TypeScript contract in `🛰️serve/⌨️command/🟦️.ts:66–86` polls the record, emits progress on phase change, returns 0 for ready (printing address), 1 for failed, 3 on timeout, and supports JSON. Port cancellation and timeout using injected clock/sleep; retain the missing-record and terminal behavior from the TypeScript implementation. This does not require supervisor ownership or journal writes. Reuse neutral `🛰️serve/🧪️tests/🧫️fixtures/journal-read.json` and Python oracle `🧪️tests/🐍️.py`; add shared wait fixtures covering transitions, timeout, failure, cancellation and output.

`logs` (`⌨️command/🟦️.ts:105–123`) reads a bounded tail and optionally follows until terminal; this is the next independent read-only cut but needs byte offsets, partial writes and cancellation parity. `stop` (:125–142) writes a stop file, polls to deadline, and on timeout kills the tree and appends stop-requested and exited events: it needs portable process custody and journal writing, so it is not just a marker write. `start` (:145–183) validates/attaches an existing launch, starts a detached supervisor, waits for its journal record and optionally awaits readiness.

The TypeScript supervisor `🛰️serve/🥾️supervisor/🟦️.ts:37–104` owns log creation and tee, heartbeat, journal append, readiness probe, no-log/ready deadlines and stop detection; its fallback tree kill (:26–34) uses a POSIX process group and Windows taskkill, preferring the owned-tree process abstraction. Rust has a Windows Job Object implementation at `🏗️build/🧱️job-limits/🪟️job-object/🦀️rust/🦀️.rs` and process supervision via owned_child in `🏗️build/🦀️test-rust/⌨️command/🦀️.rs:86`; suitability for detached supervisor lifetime and stop by identity must be established, not assumed. Current serve Rust core `🛰️serve/🧮️core/🦀️.rs` reads/projects the event journal, not a proven append or follow API; preserve serialized event compatibility and atomic append semantics before migrating start/stop. No processes or builds were launched.


## Native wait qualification

The existing launcher serves well-formed `repo serve wait <name>` calls from the native journal. The command reports a phase to stderr only when it changes. Ready, failed and stopped use the same record and summary as status. Wait uses a monotonic timeout and the existing interrupt observer, with exit statuses 0 for ready, 1 for failed or stopped, 3 for timeout, and 130 for cancellation. A missing directory returns the localized unknown-service message. An existing empty journal can continue to readiness or time out, with `{"timeout":true}` in JSON mode.

Seven neutral cases cover ready, failed and stopped records, a phase change while waiting, elapsed time with a live record, an empty existing journal, and cancellation. The existing TypeScript runner and Ajv independently passed all seven cases with 32 assertions. The physical journal probe checks unchanged files and a localized timeout. In public-command mode it enables Rust profiling and requires native phase output with no `door.runtime` or `spawn.bun` span.

The first focused launcher link was terminated by the host memory warden during critical pressure. No full Cargo build or service activation was requested for this qualification.


## Native logs qualification

The native logs route uses the journal's log path and opens a regular file for reading. It scans backward in bounded blocks to select the initial tail, preserves CRLF and blank initial lines, and reads only up to the captured file size before it begins following. The follow loop retains unfinished lines across reads, including split UTF-8 bytes, then drains a final partial line after a terminal journal record. Following a live service remains cancellable with exit 0. The command leaves the log and journal untouched.

The neutral fixture covers fractional and integer tail selection, CRLF, consecutive blank lines, split UTF-8 and an unterminated final line. The physical journal probe also includes missing-log output, terminal drain, and interrupt behavior. Two focused Bun oracle tests passed 37 assertions. The exact launcher probe compiled the combined native wait and logs implementation to metadata using its release dependencies and a 256 MiB admission. The linked public fixture remains pending after the host memory warden interrupted the earlier focused link.


## Private stop custody

The existing journal records supervisor and child PIDs. Those records alone confer no authority to terminate a process after a stop deadline. The private escalation seam consumes a separately captured launch receipt with the supervisor and child births, the host boot, and the journal generation. It compares current journal state and native process observations, requires positively observed child ancestry, and checks cancellation before invoking the owned-tree termination port. A missing, stale or reused identity, absent ancestry, changed launch, or terminal record prevents escalation.

The native `run_admitted` and Windows Job Object helpers control processes they already own. The private seam keeps termination behind that ownership boundary. A future native supervisor must capture the receipt while it owns both processes and provide the real termination handle or reaper. The existing public stop implementation remains in service. No live service was signalled by this proof.

Two focused Rust tests passed against the pinned native process-identity dependency. The Rust fixture checked 15 decisions, including both cancellation edges and both terminal-record edges. An independent SQLite result check and Ajv schema check passed 19 assertions. Serve output now uses locked stdout and stderr writers for results, phase progress and diagnostics.


## Private start custody

The private native supervisor runs the prepared command through the existing admitted process owner. Inside the callback holding the actual child handle, it samples its own birth and the child's birth through the native process identity library and verifies live ancestry. The resulting custody receipt carries the boot epoch, journal generation and both measured births. The reporter receives the receipt and optional output pipes. The reaper retains the child handle.

The supervisor validates the serve name before spawning. Cancellation before spawn skips receipt publication. If the receipt sink fails or unwinds, the supervisor requests termination from the same native owner and waits for that owner to settle the process tree. It never signals a process by a PID read from the journal.

The independent [start custody probe](serve-start-custody-probe.py) linked the exact production seam against the pinned libraries under a 384 MiB admission. Four Rust tests passed. The native test captured a disposable child's actual birth, refused an invalid name and an already-cancelled start, and verified that publication failure reaped its owned fixture child. Ajv validated the JSON emitted from the actual successful native callback. Repo limits reported no findings.

The native seam is registered only for tests while the current combined release compiles. The public start/stop routes still use their existing owner. The next integration needs the native supervisor's launch and journal publication to share one generation authority with the stop receipt.

## Private supervisor journal

The private native supervisor creates an exclusive launch directory beneath a physically resolved caller-owned parent. It flushes each event before proceeding. A child birth and journal generation are captured together while the native owner holds the child handle. Custody publication uses the existing atomic no-replace filesystem operation after the reporter accepts the child streams. Receipt publication failure leaves termination with that same native owner.

On Unix, the launch directory and receipt are created with owner-only permissions and the directory entries are synchronized. Windows uses the filesystem publication operation with write-through semantics and inherits access control from the caller-owned parent. A Windows run with a qualified parent is still needed before the production launch can rely on that custody.

The [pinned probe](serve-start-custody-probe.py) ran seven Rust tests under a 384 MiB admission. The neutral fixture checks ordinary exit, spawn failure, cancellation before spawn, cancellation after acquiring an owned child, and reporter refusal. Each scenario checks the existing Rust reader's terminal projection and refusal to reuse a launch directory. Actual receipt data agrees with the journal generation and both PIDs. Ajv validated the emitted receipt and all five event sequences against the existing schemas. Repo limits returned zero findings.

The public shell still owns start and stop. A native production launch needs to establish the private parent, keep the heartbeat fresh, and connect child output to the journal readiness and log handling before handing authority to these routes.

## Private supervisor heartbeat and readiness

The private supervisor refreshes the authored heartbeat file by atomic replacement. It captures both child streams through the existing process-owner relay, preserves their bytes up to the log limit, and keeps incomplete lines bounded per stream. It records the first output and failure, classifies the existing readiness and failure patterns, and confirms printed local addresses by connecting to their loopback port. A custom readiness match without an address is sufficient. The supervisor uses the native reaper for deadline expiry and cancellation, and drains queued output before the terminal event.

The [pinned probe](serve-start-custody-probe.py) passed eight Rust tests under a 384 MiB admission. The neutral fixture covers ANSI-colored custom readiness, a live socket claimed as a wildcard address, an unreachable address that expires, separate stdout and stderr, an unterminated final line, and an observed heartbeat refresh while a ready child was alive. Ajv validated the native receipt and all eight emitted journal sequences. The JavaScript oracle independently checked classification against the authored patterns. Repo limits returned zero findings.

This phase keeps the supervisor test-only. Production start still needs a private generation parent with platform-appropriate ownership and a handoff from the command that prepares and launches the supervisor.

## Private generation directory authority

The private supervisor admits an existing, owner-only physical parent before creating an exclusive generation. Unix opens each ancestor without following links and verifies the effective UID and mode through the held descriptor. macOS also refuses an extended ACL. New files are opened and published relative to the held directory. A replacement path fails the inode and device check, so a redirected name receives no write.

Windows pins each physical ancestor and generation without delete sharing. Admission compares the actual owner to the current token SID and requires one explicit, protected account-only ACL entry that applies to files and directories. The native directory creation call installs that ACL atomically. The code refuses reparse attributes before taking authority over the generation.

The [pinned probe](serve-start-custody-probe.py) passed nine Rust tests. On macOS, the physical fixture admitted a private child, rejected a group-accessible parent and a mismatched account, rejected both final and intermediate symlinks, and refused to publish after replacement by a symlink. The original staging bytes remained intact and the other directory received no output. The account mismatch was exercised against the real directory ownership with a distinct expected credential. Ajv validated the native authority decisions against the fixture. The [platform probe](serve-directory-platform-proof.py) compiled the same source to metadata for aarch64 Linux musl and x86-64 Windows gnullvm. Linux and Windows filesystem execution remain unqualified. Repo limits reported zero findings.

The private parent must be established by the future public start handoff. The current public start and stop routes still use their existing owner.

## Private detached supervisor ingress

The private launcher starts a native supervisor in a detached session and exchanges bounded claims over its inherited pipes. The offer binds the launch name, session, actual caller birth and a digest of the program, ordered arguments, working directory selection and explicit environment overrides. The supervisor checks its direct parent's live birth and the prepared command before replying. The parent compares the reply with the exact child handle, the observed process ancestry and the original offer. It grants the launch only after the final cancellation and deadline check. A refusal reaps only the still-owned supervisor handle. After an accepted grant, the supervisor invokes the existing owner for the service process and its journal.

The [probe](serve-start-custody-probe.py) passed eleven Rust tests. The neutral ingress fixture covers the accepted detached launch, a changed name or command, a forged birth, an oversized frame, an unresponsive supervisor and cancellation both before spawn and before the grant. Only the accepted case creates a service journal. The live test asserted a fresh POSIX session and verified that the receipt recorded the actual detached supervisor PID. Ajv validated the native handshake against the closed contract, and the independent Node SHA-256 implementation reproduced its command digest. The test runner now uses an atomic suffix for concurrent private scratch paths. Repo limits returned zero findings.

The native ingress is test-only. It leaves public start and stop unchanged.

## Private same-executable worker

The hidden worker parses the exact internal option, ordered arguments, generation directory, launch timeouts and optional readiness pattern. The parent constructor uses the current physical executable, and the worker reconstructs the original command before the existing birth-and-command grant. It starts the existing journaled owner only after that grant. The test module remains private to the supervisor. There is no change to the top-level CLI entrypoints or public operation catalogue.

The [probe](serve-start-custody-probe.py) has a `--worker` case that runs the exact worker source from the same executable that requested the launch. The neutral fixture checks the raw quoted argument, journal event order, custody PIDs, captured bytes and refusal of direct invocations before authorization. The private implementation passes repo limits. Runtime qualification of this additional case is held while the frozen release owns the compiler lane and the host remains under the disk floor.

## Private owned stop transaction

The private stop request opens the existing physical generation and checks its journal against the protected custody receipt and live process identities. It stages a digest of those exact receipt bytes, rechecks the generation and cancellation before publication, and atomically publishes the stop file without replacement. Repeated requests for the same receipt converge. A conflicting marker or changed generation is refused.

The running supervisor compares the stop intent with the receipt it published while owning the child. It observes the intent on the existing polling interval, journals the stop request and lets the existing native reaper terminate and settle the child tree. It ignores a stale or unreadable intent. There is no termination by process ID from the control file.

The bounded same-executable [proof](serve-start-custody-probe.py) includes a ready service, a cancelled request, a mismatched receipt marker that leaves the service live, and a repeated authenticated stop that projects to the existing terminal journal. Ajv validated the stop schema against correct and malformed inputs. Repo limits passed. The added runtime case awaits the private worker link after the frozen release.

The exact macOS [worker proof](serve-start-custody-probe.py) passed against the pinned q0571dd dependencies in `20261216T072203752Z-96780-u8j3mm` and `20261216T072433007Z-2709-worpvt`. The eleven Rust tests cover launch, authority, readiness and journal behavior. The same-executable probe independently checks quoted arguments, refuses a direct worker request without its inherited grant, and validates both live PIDs against journal events. The extended disposable request altered the child birth time at the same live PID, cancelled before publication after staging, exercised concurrent and repeated authenticated stops, and retried after exit. Ajv agreed with the neutral outcomes and the stop-intent digest against the exact custody receipt. The worker remains private while the production start preparation and public disposable acceptance are still open.

The disposable worker then placed a second hard link to its journal outside the generation. The original stop reader followed the path and authorized a stop, so the exact regression failed in `20261216T072613852Z-7000-mkz6qe`. The repaired transaction reads journal and heartbeat bytes through the held private directory for both authorization observations. It uses the same event projection as public status and the physical file custody checks of the protected receipt and intent. Green run `20261216T072919194Z-17723-baxqlr` passed all eleven Rust tests, the same-worker case and the independent Ajv checks including hard-link refusal. Repo limits reported zero excess on the modified scope. The [managed producer boundary](serve-managed-producer-boundary.md) records the remaining public route proof.
