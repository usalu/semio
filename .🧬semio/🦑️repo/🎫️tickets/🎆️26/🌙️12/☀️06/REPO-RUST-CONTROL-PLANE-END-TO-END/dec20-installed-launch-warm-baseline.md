# Installed Repo launch baseline

Measured on this Mac while release `20261220T063653774Z-58842-9p4rtd` compiled. The installed generation stayed `1ae43ede178e45cffcdd8ad8c7515bdaf30db0e873c3993326f319464b2fe066` throughout. The tool environment resolved Repo directly to the immutable frontend. English and self-reinstall disabled were set for the sample. One warm-up preceded each command. A single process at a time ran 20 measured samples with a two-second deadline per sample. Output was discarded after verifying success. Timings cover process launch through exit.

| Command | Minimum | Median | Sample p95 | Maximum |
| --- | ---: | ---: | ---: | ---: |
| `repo --language=en --version` | 4.30 ms | 4.99 ms | 5.99 ms | 6.54 ms |
| `repo --language=en --help` | 3.77 ms | 4.39 ms | 4.89 ms | 4.91 ms |

The host reported a 6.1 MiB maximum resident size for the sampled child processes via cumulative child `getrusage`. These measurements cover two short routes on the frontend. Cold launch, dashboard input, MCP initialization and runtime operations require separate installed qualification.
## Public dispatcher and frontend sampled together

On 20 December at 08:23 UTC, the stable path `/Users/ueli/.local/bin/repo` and the selected frontend were sampled separately under the same concurrent release load. Each command had one warm-up, 20 sequential samples, and a two-second deadline. File identity and SHA-256 for the public binary, active frontend, and both installation records stayed the same throughout. A process-local signal enforced the deadline so the clock measured direct process waiting. A preliminary Python timeout-based run had added polling overhead and produced 40.5–41.6 ms public p95.

| Executable | Command | Minimum | Median | Sample p95 | Maximum |
| --- | --- | ---: | ---: | ---: | ---: |
| Public dispatcher | Help | 9.52 ms | 13.28 ms | 14.84 ms | 18.16 ms |
| Public dispatcher | Version | 10.30 ms | 14.39 ms | 15.31 ms | 15.36 ms |
| Direct frontend | Help | 8.14 ms | 9.35 ms | 11.09 ms | 21.27 ms |
| Direct frontend | Version | 8.61 ms | 10.31 ms | 24.82 ms | 36.73 ms |

These measurements use the previously installed binaries and a host actively compiling a release. The signed release needs its own startup sample and a separate cold-launch qualification.
