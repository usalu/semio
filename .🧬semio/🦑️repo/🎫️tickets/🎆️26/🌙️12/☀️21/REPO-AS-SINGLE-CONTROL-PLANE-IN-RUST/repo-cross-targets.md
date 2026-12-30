# Does the `repo` binary build for Linux and Windows? (read from the code, 22.12., not compiled)

Short answer: **Windows no** (two certain compile errors). **aarch64 Linux (musl): checks, but should not link.** **x86_64 Linux: nothing found.** No target can link from this Mac today: no cross C compiler is installed and `ring` needs one.

## Run

```sh
CARGO_HOME=<cargo home holding the locked crates> python3 -I check-repo-targets.py          # compiles: only when told
CARGO_HOME=<same> python3 -I check-repo-targets.py --scan                                   # compiles nothing
```

- Targets in order: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-musl`, `x86_64-pc-windows-gnu`; `--jobs=2`; `cargo check --offline --locked --keep-going`.
- One temporary target folder, removed per target and at the end; stops below 6 GiB free; logs in `🗑️generated/repo-targets/`.
- The whole graph is 607 crates per target, and build scripts and proc macros are compiled for the host. Size of the target folder is not measured.

## Certain failures

1. **Windows, compile:** `📚️library/🏗️build/🗄️cas/🪦️reclaim/🦀️.rs:8` imports `std::os::unix::fs::MetadataExt` without `cfg` and uses `ino()` (l. 223) and `nlink` (l. 250).
2. **Windows, compile:** `📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧹️apply/🦀️.rs:9`, same import, `dev()` (l. 103, 112), `blocks()` (l. 208).
   Both crates are direct or indirect dependencies of `repo` (CLI, cache status, gc-once), so these stop the binary. Long-term fix: one owned file-facts type (identity, link count, volume, allocated size) with a unix and a Windows lane, used by both.
3. **All three targets, C dependency:** `ring 0.17.14` (with `cc 1.8.0`), pulled in by `ureq` → `rustls`. Without `x86_64-linux-gnu-gcc`, `aarch64-linux-musl-gcc`, `x86_64-w64-mingw32-gcc` (none installed, no `zig`) its build script fails. The script therefore stubs CC and AR for the check: that type-checks all Rust, and proves nothing about the C code. A release build needs a real cross compiler or a native host per target.

## Likely failure that `cargo check` cannot show

4. **aarch64 musl, link:** `🤝️shared-worktree/🔁️replica/🧳️engine-sets/🦀️.rs:133` declares `extern "C" renameat2` for every Linux. The musl `libc.a` shipped with the toolchain does not define `renameat2` (checked with `llvm-nm`; all other declared libc functions are there). Fix: call the existing rename owner `📁️filesystem/🛡️durability/🔀️rename`, which uses the system call on aarch64 and x86_64. It needs an exchange flag exposed.

## Builds, but does less on Windows

- `engine-sets` atomic exchange answers `Unsupported`.
- Checkout-generation stamps (chain.patch, not applied yet) answer `Unsupported` off unix, so the TypeScript check stays.

## Path length

- Sources: longest `.rs` path under `🧰️framework` is 189 UTF-16 units relative to the checkout; longest manifest-declared `path` joined unnormalised is 218. With a checkout root of about 35 characters this stays under 260. A deeper checkout root breaks Windows tools without long-path support (the C compiler and linker first).
- The runner keeps its target folder in the temporary directory, not under the ticket folder, for the same reason.

## How this was read, and its limits

`check-repo-platforms.py` follows the module tree of every local crate that `repo` depends on, evaluates `cfg` per target and reports OS-specific paths and symbols that stay active, plus unqualified calls to names that are configured out. 607 crates, about 2500 files, no unresolved module. It does not see method calls, type mismatches (for example `c_ulong` against `c_int` requests on musl), items created by macros, or third-party crates. The compile run is the proof.

Left after comparing with the macOS result: the two Windows imports above. The other `cfg-gap?` rows are name clashes (`take`, `alive`, `new`, `drop`), not platform gaps; `new` was sampled, not checked row by row.

## Fixes: `ports/cross-targets/fix.patch` (not applied, not compiled)

- `cas reclaim`: file index and link count in a unix and a Windows lane. Windows reads them from `EntryFacts` of `semio-framework-filesystem-workspace` (new dependency and lock entry); an object that cannot be opened counts as shared, so it is kept.
- `unit-hashes apply`: volume check and occupied bytes in unix and other lanes.
- `engine-sets`: the Linux exchange calls the existing rename owner (system call on aarch64 and x86_64); `ENOSYS` or `EINVAL` answer "not possible" and the caller renames.
- Applies on the tree with and without `chain.patch`. Its own turn: `check-repo-targets.py` is the test, plus the reclaim, unit-hashes and engine-set tests on macOS.

## `ring`: who needs it and what could replace it (description only)

- In `repo` only `ureq 2.12.1` → `rustls` → `ring`, and `ureq` only for `🎛️dashboard/🎛️console/🧠️kernel/🤝️peer/🦀️.rs` (dashboard to peer console: `https`, or `http` on loopback).
- An own client already exists and is in the graph: `semio-framework-repo-fleet-http` (`🌐️remote-cache/🛰️fleet/📡️http`), HTTP/1.1 GET and POST with deadline, cancellation, size bound and the system's TLS (Secure Transport, SChannel, OpenSSL loaded at run time, so no C compiler and no linked library). Replacing `ureq` there removes `ureq`, `rustls`, `ring` and `webpki-roots` from `repo`.
- What changes: the client answers a buffered body, while `forward` hands out a stream (needs a bounded buffer or a streaming call in the client); Secure Transport stops at TLS 1.2, so a peer that only speaks 1.3 would be refused on macOS; a Linux without OpenSSL refuses `https` instead of bringing its own.
- `os/📇️directory/🔌️client/🖥️native-transport` also uses `ureq`; it is not part of `repo`.

## `ureq` replaced: `ports/cross-targets/peer-without-ureq.patch` (not applied, not compiled; only together with the connector patch below)

- `semio-framework-repo-fleet-http`: `open_via` hands out head and body; the body has a byte limit, a silence bound and cancellation, and the buffered calls now read through the same code. Header or target with a line break is refused. `Channel` is now `Send` (with `unsafe impl` for the OpenSSL and Secure Transport sessions; the Windows one is plain data, to be confirmed by the Windows check).
- Peer transport: same connector and system roots for both calls, no redirects. Forwarded answers are limited to 32 MiB, streams to 1 GiB (before: no limit); a client that goes away cancels the read.
- Changed trust: the roots of the system instead of the list bundled with `ureq` (`webpki-roots`). A CA installed on the machine is now trusted, a root the system does not have is not. Host name and chain are still checked by the platform.
- Shared cases `🧫️fixtures/🔣️streaming.json` against a local server, in Rust and, as a second opinion, with `fetch`.
- Apply after `chain.patch`, names wiring and `fix.patch`, in one turn with the next section (alone it would hold `https` peers on macOS at TLS 1.2).

## TLS 1.3 kept: `ports/cross-targets/network-framework.patch` (not applied, not compiled)

Decided: no platform loses TLS 1.3. The patch applies on top of `peer-without-ureq.patch`; the two go in together, as one turn.

- `Connector::connect(host, port, trust, wait)` replaces the connected `TcpStream`; `tls::dial` is the plain half, `Cleartext` serves `http`. `Channel` gained `set_write_timeout`, `Error` gained `Unreachable`.
- macOS: `Network.framework` replaces Secure Transport. Block literals by hand, one serial queue per connection, a condition variable for the blocking `read` and `write`. Verify block with the previous `SecTrust` evaluation.
- windows: `SCH_CREDENTIALS` with TLS below 1.2 disabled (the old `SCHANNEL_CRED` could not offer 1.3 and left the minimum to the system); post-handshake messages (`SEC_I_RENEGOTIATE`) are handled. Needs windows 10 1809.
- OpenSSL: minimum 1.2 as before; a write on a stalled socket now ends at its timeout (it looped).
- Cases: `🔒️tls/🧫️fixtures/🔣️.json` (1.3 only, 1.2 only, 1.1 refused, expired, wrong host, unknown issuer, client-only certificate, extra root not carried over, cut off without `close_notify`, silent after the handshake, cancelled handshake), each also asked of `curl`; the offered versions read from the client hello; cancellation of a connect and of a send; the byte limit over TLS.
- `serde_json` as dev-dependency of the http and tls crates (the streaming tests of the peer patch used it without declaring it).

Review repairs (`ports/cross-targets/review.md`): 1 resumption and tickets off, a connection needs its own evaluation; 2 server usages requested (the old structure layout could not carry them); 3 an error is never a clean end; 4, 5 OpenSSL minimum checked, error queue cleared; 6 resolving and connecting observe cancellation (on a thread, abandoned calls end by their timeout); 7 `Channel::send` replaces `Write` and observes cancellation; 8-10, 12 as proposed; 11 `X509_V_FLAG_PARTIAL_CHAIN` removed; 13: extra roots are now scoped to the names of a peer (`Trust::Peer`), revocation stays as the platform does it and is documented. Name resolution sits behind `Resolver`, with a case that never answers. Details at the end of `review.md`.

Checked: the Rust parses with `rustfmt`; all seven patches apply in sequence on copies; the certificate recipe and the `curl` side of the cases ran on loopback on this Mac. `curl` with LibreSSL takes a cut answer as complete (exit 0), so that case accepts 0 or 56 from it and is stricter for ours. Not checked: nothing compiled; no backend of ours has run; the TLS tests now build on windows but have never run there.
