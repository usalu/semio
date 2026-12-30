# Review: TLS of `repo` (peer-without-ureq.patch + network-framework.patch)

Reviewer: a4e16. Read from the patches and a scratch copy with both applied; nothing compiled or run. API behaviour marked **(verify)** rests on my knowledge of the system APIs, not on a header read or a run.

Paths are below `📚️library/🏗️build/🌐️remote-cache/🛰️fleet/📡️http/`. Line numbers are of the patched files.

## Verdict

No path found that accepts a wrong host, an expired or an unknown-issuer certificate on a first connection. Two gaps can accept what must not be (1, 2), one can pass a cut-off answer as complete (3).

## Must fix

| # | Severity | Where | How it goes wrong | Repair |
|---|---|---|---|---|
| 1 | High (verify) | `🔒️tls/🍎️macos/🦀️.rs` 144-156, 317-324 | TLS resumption is left on. The session cache of the process may resume a session without calling the verify block. A connection with `Trust::default()` to a host:port that an earlier connection reached with an extra root would then be accepted. `ready` is accepted without proof that `verify` ran. | `sec_protocol_options_set_tls_resumption_enabled(false)` and `..._tickets_enabled(false)`; set `verified` in `verify` and require it before `Ok` (fail closed). Case: same server, first with its root, then without: second must be `untrusted`. |
| 2 | Medium (verify) | `🔒️tls/🪟️schannel/🦀️.rs` 99, 104 | The chain is built without a requested usage. `CERT_CHAIN_POLICY_SSL` is not known to enforce the server-authentication EKU, so a certificate of a trusted CA issued for another purpose (client, code signing) with a fitting name may pass. Microsoft's samples request the usage. | Request `1.3.6.1.5.5.7.3.1` (and the two SGC OIDs) in `ChainParameters.usage` with `USAGE_MATCH_TYPE_OR`. Case: certificate with `extendedKeyUsage=clientAuth` must be `untrusted` on all three. |
| 3 | Medium | `🔒️tls/🍎️macos/🦀️.rs` 196-202, 340-342 | `last` is true when `complete` and the context is null, also when `error` is set; `read` looks at `ended` before `failure`. A reset can thus read as a clean end, and a body without length (`Framing::Close`) is returned cut off as complete. | Set `ended` only when `error` is null; report `failure` before `ended`. Case: server drops the socket without `close_notify` on a body without length: must be an error on all three (whether Network.framework itself reports that truncation: verify with the case). |
| 4 | Medium | `🔒️tls/🐧️openssl/🦀️.rs` 138-140 | Return values of the minimum version (`SSL_CTX_ctrl` 123) and of the default verify paths are ignored. If the version call is not honoured by a library, TLS 1.0/1.1 is silently allowed. | Fail with `Unavailable` when the version call returns 0. |
| 5 | Medium | `🔒️tls/🐧️openssl/🦀️.rs` 155, 176, 194 | The thread's error queue is not cleared before `SSL_connect`/`SSL_read`/`SSL_write`. A stale entry (e.g. from shutting down a failed session) makes `SSL_get_error` report a failure where it should report want-read. The documentation requires an empty queue. | Load `ERR_clear_error` and call it before each of the three. |
| 6 | Medium | `🔒️tls/🦀️.rs` 65-79; `🦀️.rs` 186 | Linux and Windows: name resolution has neither deadline nor cancellation, `connect_timeout` ignores cancellation until it returns. macOS covers both. | Resolve on a thread and wait in slices; connect in slices or non-blocking with a poll that looks at `cancelled`. Case: cancel during a connect to an unrouted address. |

## Should fix

| # | Severity | Where | Note |
|---|---|---|---|
| 7 | Low | all three `write` | A write is bounded by its timeout but never looks at cancellation (up to the whole head deadline). |
| 8 | Low | `🪟️schannel` 238-245, 254 | `SEC_I_RENEGOTIATE` also covers a real TLS 1.2 renegotiation; the certificate is not checked again. Only the authenticated server can start it. Compare the remote certificate after resuming. |
| 9 | Low (verify) | `🪟️schannel` 197-212 | After `CONTINUE_NEEDED` with nothing pending, a 50 ms read timeout leads to another `InitializeSecurityContextW` with an empty token. Call it only after new bytes. The same at 239-242 after a `WouldBlock`. |
| 10 | Low | `🪟️schannel` 205 | `SEC_I_INCOMPLETE_CREDENTIALS` (server asks for an optional client certificate) fails the connection. |
| 11 | Low | `🐧️openssl` 142 | `X509_V_FLAG_PARTIAL_CHAIN` set for extra roots also turns any intermediate of the system store into an anchor. |
| 12 | Low | `🍎️macos` 245-248 | A null host string or a failing `SecTrustSetPolicies` is not checked; return `untrusted`. |
| 13 | Info | all | Extra roots are additive and vouch for any host; no revocation check is requested on any platform; the peer now trusts the system roots where `ureq` trusted its built-in set. |

## Memory and threads (macOS)

Checked and found sound: block layout, copy/dispose pairing with the `Arc`, stack blocks living across the calls that copy them, no cycle from the shared state back to the connection, release of the queue from its own thread, callbacks after `force_cancel` holding their own reference, no synchronous dispatch onto the callback queue, async calls made under the lock. One remark: `SecTrustEvaluateWithError` runs on the connection queue and may fetch over the network; the caller's wait still observes deadline and cancellation.

## What the cases prove

| Property | macOS | Linux (OpenSSL) | Windows |
|---|---|---|---|
| wrong host, expired, unknown issuer | yes | yes | **nothing**: tests are `cfg(all(test, unix))` |
| TLS 1.2 and 1.3 accepted | yes | yes | no |
| **below 1.2 refused** | **no case** | **no case** | no |
| extra root does not carry to the next connection | no | no | no |
| certificate not for server use | no | no | no |
| cut-off answer without `close_notify` | no | no | no |
| silence, deadline, cancel in handshake | yes | yes | no |
| cancel in resolution, connect, write | no | no | no |
| byte limit over TLS | no (plain only) | no | no |

The OpenSSL case against a library loaded by path prints "skipped" and passes when none loads. SChannel has only been type-checked: it should not be called done before one Windows run.

## After the review (aff713, decisions of the coordinator)

### Extra roots are scoped to a peer

`Trust` is now `System` (default) or `Peer { names, roots_pem }`; `Trust::anchors(host)` is the only way a backend gets extra anchors, and it gives none for a host outside `names` (ASCII case and a trailing dot ignored, no wildcard, no suffix match). Cases: `scope` in `🔒️tls/🧫️fixtures/🔣️.json` (runs on every platform, no network), `extra-root-for-a-foreign-host` against a local server, and the same through the fleet fetcher.

Is the gap there today? Read from the tree as it is now:

- Peer route (`🎛️console/🧠️kernel/🤝️peer`, `ureq` 2 with default features): no TLS configuration, so the bundled `webpki-roots` alone. No extra root can be given. No gap.
- Fleet fetch route (`semio-framework-repo-fleet-http`): `Trust::roots_pem` anchors vouch for any host of the connection, on all three backends. No production code sets them (`Fetcher::new` and the facts probe use `Trust::default()`; only one test sets a root). A latent gap in the type, not a reachable one.

So nothing in production hands the fleet's authority to `Trust` yet: whoever wires it has to name the peer.

### Revocation

Left as the platform does it, and said so in the module documentation of the seam: macOS what `SecTrust` does on its own for a TLS server (not measured), windows and OpenSSL no check. This replaces item 13 for revocation.

### Name resolution

`dial_with(resolver, ..)` takes a `Resolver`; a resolver that never answers is the case for cancellation and for the deadline. It covers Linux, windows and plain `http`; on macOS `https` resolves inside `Network.framework`, where the connect loop observes both and there is no interface to stub.

## Check of the repair (a4e16)

Read the newest `network-framework.patch`, applied on `peer-without-ureq.patch` to a scratch copy of `📡️http`; the transport test hunk passes `git apply --check`. Changed Rust parses with `rustfmt`. Nothing compiled or run.

Items 1–12 are repaired, and the scoping of extra roots holds: all three backends take anchors only from `Trust::anchors(host)`, and no connection is reused across two `Trust` values. Checked against the Windows layouts and constants: `CERT_CHAIN_PARA` (both usage matches at offset 8, `USAGE_MATCH_TYPE_OR` = 1), `SEC_I_INCOMPLETE_CREDENTIALS`, `SEC_I_RENEGOTIATE`. The two macOS resumption symbols are in the SDK headers. The cancel-during-send case blocks as intended on the server side (`s_server` stdout is no longer drained).

No finding blocks the turn.

| Severity | Where | Note |
|---|---|---|
| Low | `🪟️schannel` `read`, `resuming` branch | `SEC_I_INCOMPLETE_CREDENTIALS` is answered in the handshake only. A certificate request after the handshake still fails the connection. |
| To observe | `🍎️macos` `received` | Whether a cut without `close_notify` arrives as an error or as a clean end is known only from the case `cut-off-without-close-notify`. A clean end would need another signal than `is_complete`. |
| To observe | `🍎️macos` `send` | Cancellation of a send relies on `contentProcessed` waiting for the transport; the 64 MiB case shows it. |
