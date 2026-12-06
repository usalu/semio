# Stage Lock Cargo Timing

The registered Cargo subprocess accounts for nearly all measured Stage lock latency. Within that registered route, the tool’s own Cargo update took 35–106 ms. Each physical process was matched to the full Stage run interval and to the one completed `cargo:update` ledger group with request fingerprint `b0bbb2a2df28a47b`.

| Candidate and locale | Registered command | Before Cargo launcher | Compiler Store | Setup after Store | Actual Cargo |
|---|---:|---:|---:|---:|---:|
| e86a9ccc94ef EN | 141.535 s | 131.031 s | 3.806 s | 6.477 s | 42 ms |
| e86a9ccc94ef DE | 128.284 s | 107.520 s | 2.996 s | 17.515 s | 35 ms |
| 6f58d57c9364 EN | 148.260 s | 135.236 s | 3.924 s | 8.631 s | 106 ms |
| 6f58d57c9364 DE | 54.801 s | 48.251 s | 1.488 s | 4.853 s | 39 ms |

The earlier captures establish the location of their largest delay relative to the launcher boundary. They lack the phase records needed to assign that delay to one earlier operation. The exact registered child with diagnostic profiling on 6f58, using a fresh three-file physical workspace and the same Cargo arguments, completed successfully in 289.987 s. It loaded Source inventory from its memo in 0.276 s, then spent 5.794 s on the native materializer’s verified 45,502,281-byte image. Its compiler Store phase took 271.493 s, including 269.060 s in the Rust fixed-image open. Downstream setup took 8.726 s, actual Cargo update took 100 ms, and result consumption took 2 ms. The runtime entry’s separately authorized Source capture took 121 ms.

The live lease graph showed Stage Cargo PID 96614 third in line for shared access to the Rust image. It waited behind the exclusive cache reclamation request from PID 73511, which waited behind the shared image held by PID 66557, the verified captured child of official macOS release PID 66158. Removing an admission in this path would change that observed reclamation order. The Stage dependency-free fast verification already eliminated a second registered process while continuing to compare the actual lock bytes from Cargo.

The exact 6f58 English changed-lock replay passed. The first German replay retired at its 360-second fixture deadline under the active release. A separate exact German replay after the image queue drained passed in 55.082 s, including actual byte and base parity with the independent Cargo oracle. The prior e86 exact bilingual changed-lock run also passed.

[Phase correlation](🗑️generated/routes/stage-lock-cargo-phase-correlation.json) · [Registered child diagnostics](🗑️generated/routes/stage-lock-cargo-profile.stderr) · [Lease chain](🗑️generated/routes/stage-lock-rust-image-lease-chain.json) · [Latest Stage public replay](🗑️generated/routes/native-stage-lock-6f58-public.log)
