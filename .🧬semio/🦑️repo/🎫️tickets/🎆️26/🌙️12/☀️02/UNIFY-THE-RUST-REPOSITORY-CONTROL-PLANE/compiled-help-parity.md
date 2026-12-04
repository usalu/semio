# Compiled help parity and latency

## Public language parity

The accepted source-bound macOS release executable had SHA-256 `02387166e41c7dddb04012f56254f4200e3f009f04446fcc41dbe74e902e9e96`. The compiled-help candidate had SHA-256 `303d991ee937e88baf002cdfbc152c890dc71d1eae4427df4c259c41d7843c8a`. Both were frozen before comparison and hashed again after the last launch. The candidate is the ticket build over the release dependency outputs, so this check does not establish a new canonical compiler receipt or user installation.

The 101 catalogue pages per language match the public route inventory including the root. Both binaries ran every English and German page through long inline language and short split language syntax. Eight more cases exercised implicit and empty root help, separate and inline backend and worker options, the child argument separator, environment and explicit locale precedence, and the affected test alias. The candidate matched every maintained page byte for byte, including the build catalogue prefix of the root. The root's appended native help also matched the accepted binary. Status and stderr had zero unexplained differences.

The 26 differences across 412 invocation comparisons all came from one authored English/German `--peak-mb` description update in the root, `scheduler` and its four subcommand pages. The accepted executable matched the old help fixture from its original sealed `3833a9eba7ad` source cut on those pages. The candidate matched the current fixture, which now documents a minimum reservation that the learned estimate can raise. The same update accounts for the two implicit root cases.

The maintained TypeScript catalogue oracle and native command-tree tests passed 19 tests and 3,882 assertions. The TypeScript tests independently regenerated every help fixture from the authored catalogue, including the locale and option scopes. The seven command-tree tests executed the exact compiled-help candidate. A further independent control-interface run by the dashboard workstream passed all 13 maintained interfaces on the same candidate.

## Interleaved process timings

The normal capacity gate admitted one 768 MiB benchmark process. The script alternated `previous → candidate` and `candidate → previous` within each pair, discarded two warmup pairs, then kept 25 launches for each binary and command. Each launch used the same checkout and explicit locale, with full stdout and stderr captured. The profile probe found `cli.fast.served` and no `door.runtime` for both binaries on all 16 cases. The timings are wall milliseconds for directly invoking each binary.

| Locale and page | Previous median | Candidate median | Previous p95 | Candidate p95 |
| --- | ---: | ---: | ---: | ---: |
| en root | 9.78 | 10.40 | 14.55 | 12.75 |
| en run | 11.04 | 10.70 | 14.50 | 13.52 |
| en test-file | 10.83 | 8.48 | 13.59 | 12.02 |
| en show projects | 10.06 | 8.93 | 13.75 | 15.72 |
| en tools exec | 8.71 | 7.83 | 13.23 | 11.78 |
| en cache verify | 8.41 | 8.13 | 13.37 | 12.23 |
| en fleet status | 10.91 | 8.49 | 13.13 | 11.84 |
| en conformance plan | 8.29 | 8.21 | 12.87 | 11.86 |
| de root | 9.83 | 10.56 | 14.12 | 13.36 |
| de run | 9.11 | 8.49 | 13.63 | 13.21 |
| de test-file | 8.24 | 8.28 | 12.19 | 12.95 |
| de show projects | 9.07 | 8.61 | 13.47 | 12.93 |
| de tools exec | 8.31 | 9.09 | 12.53 | 11.78 |
| de cache verify | 10.45 | 9.09 | 13.18 | 12.26 |
| de fleet status | 8.04 | 9.04 | 12.08 | 13.48 |
| de conformance plan | 9.04 | 9.22 | 12.66 | 11.85 |

Ten of 16 medians improved in the admitted run. The median of command medians went from 9.09 to 8.77 ms. The candidate's worst sampled p95 was 15.72 ms, against the previous 14.56 ms. A separate earlier interleave under lower observed contention measured 5.91 ms and 5.49 ms medians of command medians. Help remains native even on the previous release, and the small wall-time differences vary with shared host load. This compares the two frozen executable builds and does not isolate a code-generation effect from other differences between them.

## Reproduction

Run `verify-compiled-help.py PREVIOUS CANDIDATE BUILD_ROUTES --previous-catalogue ACCEPTED_SOURCE_HELP_FIXTURE` through `repo tools exec --light python`. The retained source fixture path is the ordinary build operation help fixture within the source cut named by the accepted release receipt. Both candidate and previous must be physical frozen copies throughout the run. The script exits nonzero for unexplained output changes or when a candidate fails the current authored fixtures.
