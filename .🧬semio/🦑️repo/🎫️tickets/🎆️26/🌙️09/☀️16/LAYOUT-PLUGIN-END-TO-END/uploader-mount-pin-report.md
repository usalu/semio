# Rust Cache Uploader Mount Pin

The detached fleet uploader used its cache root as its working directory. When that root lives on the Rust image, an idle uploader holds the mounted image even after uploads stop. The uploader can live while retries remain, so active jobs may also access the image independently of its working directory.

The uploader now receives the host home directory as its working directory through the spawn-options interface. This is independent of workspace roots, retained checkouts and source snapshots. Its cache root argument is resolved before changing directories. This assumes the user's home directory is outside the Rust image. Existing workers retain their old working directory until they exit.

This change does not acquire or honor the Rust image lease, stop an active upload, or protect a queued spool from image reclamation. Reclaim needs a separate cooperative protocol for active upload I/O and spool custody.

## Verification

- The ticket's uploader-host-cwd-check.cjs passed through repo tools exec --light node: it checks the actual spawn-options implementation, host-home call site, absolute cache-root argument and a real subprocess working directory.
- repo test-file --remote-only for the uploader suite did not run: no idle machine was available.
- A local typecheck was cancelled after it remained pending and its snapshot preceded the final change.
- No native build or image reclaim was run for this change.
