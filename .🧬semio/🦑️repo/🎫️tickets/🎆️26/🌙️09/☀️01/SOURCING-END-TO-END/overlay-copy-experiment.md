# Overlay Copy Experiment

Two isolated samples created 6,000 regular 128-byte files in 60 directories, three relative links (file, directory and dangling), and a root `.cache` entry that must be omitted. The two outputs were each verified against a separately constructed manifest for file SHA-256, file mode and link text, and checked for unexpected leaves. Each tree had 768,000 bytes of regular file content, well below the 40 MB apparent limit. Samples and outputs were deleted after each trial. The reusable experiment input remains in `overlay-copy-experiment.mjs`.

| Order | `fs.cp` filter | Four-wide prototype |
| --- | ---: | ---: |
| cp first | 1,644 ms | 742 ms |
| bounded first | 1,241 ms | 592 ms |

This small macOS sample suggests a 2.1–2.2× copy-phase opportunity but does not measure source-cut verification, larger payloads, other filesystems, peak memory or production startup.

The prototype is not production-ready. Path-based `copyFile` follows source symlinks; a prior lstat or directory witness is not atomic with the pathname copy, so concurrent replacement of a source file or ancestor may lead outside the source or block on a special file. A later byte proof cannot prevent that read. A portable descriptor-relative no-follow clone must be established through an appropriate native interface before claiming the requested custody. The prototype also does not yet preserve all directory modes, Windows junction semantics, directory replacement behavior, exclusive conflict/error ordering, bounded path rules or the original 256-entry cancellation/yield cadence. Batch work must drain before cleanup on error or cancellation. The root `.cache` exclusion applies only at the root; nested entries must retain their current treatment. No production copier was changed.
