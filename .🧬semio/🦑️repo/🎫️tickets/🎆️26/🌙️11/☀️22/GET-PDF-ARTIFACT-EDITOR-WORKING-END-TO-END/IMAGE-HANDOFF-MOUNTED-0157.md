# PDF sampled image buffer handoff

The reference image lifter now passes its owned decoded byte buffer into `lift_image`. The packed-sample branch reuses that allocation after geometry validation. Artifact-backed codecs still read the buffer and use their existing resource admission. The recursive referenced-parameter path transfers its newly owned temporary. The graph source and separately published stream role retain their existing custody and conservative grant.

The full workspace call search found two direct callers. The exact-anchor draft and independent PyMuPDF/pypdf checks passed before applying. Those checks preserved the Flate samples, JPEG bytes and geometry and rejected a short sample buffer. Both edited live Rust files passed the pinned Rust syntax parser and the scoped diff check. The new native regression uses the same 2 × 2 RGB sample vector and checks content, allocation identity and short-buffer refusal on the actual image lifter. The native crate test and frozen browser measurements remain pending.

The edit was applied while Rel18 remained in its outer memory queue and before Cargo took the capture. The guarded ticket script confirms both source files’ exact ranges and checks that no Rel18 compiler has started. The tested optimization removes one intermediate contiguous byte copy on the cold Samples route. The R5 8 MB first-edit Wasm warning still requires a runtime attribution and comparison. See [the ICC route audit](ICC-IMAGE-IMPORT-PAID-0115.md).

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml' -p semio-s-artifact-stdio-pdf-mut-base-4 --lib native_sample_lift_keeps_the_owned_buffer_after_validation
```

The targeted native Cargo test queued behind the release at a 4,939 MiB estimate. I stopped that owned test request before it compiled so the candidate retains priority. The stand-alone geometry and content oracles and Rust parser results are the available verification for this edit so far.

The corrected 1,024 MiB carried run entered the PDF package’s actual workspace and compiled through 616 distinct dependency notices. The snapshot dependency requested 3,020 MiB total and ended its 120-second supplemental admission window before compiling. Warm retries then twice hit admission timeouts on the binary editor dependency at a 1,664 MiB forecast. No code diagnostic occurred and the image regression itself did not execute. I stopped only that owned retry at 02:41 UTC. The pinned small native harness uses the exact live sample-selection and validation statements with controlled geometry/resource stand-ins and is separately queued. Both direct callers, the independent reader vectors, and the scoped Rust parser checks remain verified.

The standalone exact-source Rust witness completed with exit 0 at approximately 03:01 UTC through normal 256 MiB admission. The extracted cold branch preserved allocation backing and bytes, refused the invalid layout and kept the sampled-artifact branch separate. Its fixtures and controlled image/graph stand-ins are in the ticket. This establishes the boundary operation, while the full image crate regression and exact refreshed browser ICC open remain pending.
