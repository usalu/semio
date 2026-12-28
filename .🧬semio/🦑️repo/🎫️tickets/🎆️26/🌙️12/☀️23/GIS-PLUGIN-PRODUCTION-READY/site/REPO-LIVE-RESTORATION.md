# Live repository tool source recovery

At 04:10 UTC the live repository tool could not import the packed-storage reader declaration. It fell back to the installed generation. The next live attempt exposed the missing fleet store-read classifier and its adjacent JSON rule.

The supported fleet mesh read returned independently matching bytes from five replicas. The recovery verified the byte counts and SHA-256 digests and restored the files at their authored paths without replacing existing files or changing the Git index.

| Source path suffix | Bytes | SHA-256 |
| --- | ---: | --- |
| `🗜️packed/🎓️reader/🟦️.ts` | 1770 | `c9aa1c482101aacabdb106fd81d59fec47cfff641590e95c0a147b5f29182ef3` |
| `🛰️fleet/🚧️refusal/🪞️store-read/🟦️.ts` | 2346 | `a7f9009c252bc981bf6029e49cab407f8195d808bb79ba242b80a10fcae8d517` |
| `🛰️fleet/🚧️refusal/🪞️store-read/🔣️.json` | 60 | `03f7ca2e4556118535af3bd30efd62e627fe59639ac21e41a1bc4e69ca93020e` |

The packed-storage test entry points imported a shared fixture helper that was absent locally and on the queried peers. Added the fixture helper at its existing import path. It creates a unique synthetic installed-reader generation below the test scratch root, uses the declared Unix and Windows layouts, and restores the environment after each file's suite. It affects tests only.

Both existing packed and synchronous-store suites passed in the same Bun invocation. They ran 19 cases with 387 assertions and used the existing Python codec oracle. The live `repo fleet why-not-ready g1-m07` command now loads without the sealed fallback. Its worker still reports a readiness-loop failure. The GIS and Stdio compiler admission and the rollout of the restored files to other machines are separate pending checks.

## Component-driver source recovery

The full GIS and Stdio grant was admitted around 04:20 UTC. The live script loader hit missing source inputs before starting Cargo and exited with its retryable status. It returned queue timestamp `1798343281288`.

The confirmed missing files were recovered without replacing any extant source. The input-store module had two variants across the fleet. Six peers, including two that had just applied the source, supplied the same bytes. This version exports the function used by the live caller. The single divergent peer was left untouched. The other recovered files matched across the peers that supplied each path.

| Source path suffix | Bytes | SHA-256 |
| --- | ---: | --- |
| `🗃️unit-cache/🧹️gc/🧾️stamps/🟦️.ts` | 2510 | `f6fb30491349be6522b1324499477a747c67e598a0a1557ac0fb87ebdd6b1fa2` |
| `🧹️gc/🧾️stamps/🧬️schema/🔣️.json` | 726 | `83a9c8a7b79d5996d6d2950f9bf51a3f27dd69d3309bef0d72c0bf712491f1b3` |
| `🏃️process/📦️artifacts/♻️input-store/🟦️.ts` | 9450 | `dcc5ba4ec2749c86b1f35d8b02444a2cf5144e689f26ac83edad5f9ca5292a72` |
| `📦️artifacts/♻️input-store/🧬️schema/🔣️.json` | 1858 | `5993178a84054976ac10ccdf5af6446d43fb7f8ef5192194fa7c319d82343e93` |
| `📦️artifacts/🏗️native-build/♻️component-product/🟦️.ts` | 11635 | `e2a53185f6dd27c5af738d5c3e5720fe43efa88ea4a9dc3cffbe8990331654c6` |
| `🏗️native-build/♻️component-product/🧬️schema/🔣️.json` | 2362 | `2b0e60447587058bd946ef96bf069970ca67bf1412aada50b4630bee163fe519` |
| `🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts` | 1643 | `c457ba3fee83e42baf3c4561a8fce55ce2ea60462df6f89fbc2c577d9622af65` |
| `📦️artifacts/🕸️wasm-build/♻️reuse/🟦️.ts` | 5486 | `a605b54d01329eabb6e95606a2962fec4d3ce8b38d4f7379aaa7183fd9d5b8dc` |
| `🏗️build/🚧️limits/🔗️references/🟦️.ts` | 17617 | `f441c74503110e6c0f506df17e50ac7f85e640fbbd156b37c0d656659769d5af` |
| `🏗️build/🚧️limits/⚖️judge/🟦️.ts` | 4417 | `b23809d591d23d36200bfaa3d628a1360dd1c92aa1c870a767a17fdbb2f87669` |

The component command, source-closure runtime, artifact facade, Cargo dependency client and component driver all loaded successfully without a build. A Bun static scan traversed 2,728 reachable source files and reported zero unresolved relative imports. The build was then reissued with the launcher-supplied queue timestamp and the original frozen snapshot.
