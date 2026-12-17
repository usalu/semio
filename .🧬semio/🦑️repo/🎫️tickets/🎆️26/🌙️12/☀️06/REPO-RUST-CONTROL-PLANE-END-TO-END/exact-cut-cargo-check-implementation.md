# Held Release Cargo Check

The private release workflow accepts `--check --language=en --resume-cut ROOT SHA256` for the Cargo library and binary check. The release owner selects the canonical release manifest. The relay takes a shared retained-checkout holder, compares its digest and root with the request, checks the manifest's physical path, and keeps the holder until the compiler and verification settle. The JSON success record identifies the digest and the two check target classes.

The check's Cargo arguments select the library and the declared `repo` and `repo-dispatch` binaries. Cargo's lock-backed dependency preparation still traverses the dependency records needed by its fetch operation.

The same live managed relay serves normal and held Cargo invocations. The held branch carries the original workspace for the registry, scheduler, compiler store and writer leases, and the cut for Cargo's working directory, manifest, and configuration. It uses the retained graph planner’s immutable lock custody. Live lock repair and generated source preparation are skipped in this branch. Existing dependency preparation can populate the approved registry using the original caller’s network grant. Cargo receives `--locked`; compiler outputs stay under the live governed lane. The final strict verification checks the held digest and rejects extra source entries. Cancellation from the original invocation, scheduler, or capacity grant reaches the compiler control.

| Verification | Repo run | Outcome |
| --- | --- | --- |
| Authored Bun selector test | `20261217T004035370Z-24884-91qqp6` | 12 assertions passed |
| Independent Ajv and Node path oracle | `20261217T004121086Z-25722-uxphl0` | The same 12 portable vectors passed |
| Final source transpile and wiring inspection | `20261217T004256986Z-27845-lerkel`, `20261217T004257058Z-27843-fz2l9u` | Process relay, Cargo orchestration, release owner, and private entrypoint |
| Private help and missing-cut refusal with valid language | `20261217T004146246Z-26321-je1e2s`, `20261217T004256984Z-27844-l4cxg6` | Exit 0 and expected exit 1 |
| Authored release module load | `20261217T004348207Z-28771-fs9lzc` | Live module exported the check after the shared capacity policy repair |
| Read-only Cargo capacity source inspection | `20261217T004356231Z-29128-8m9mpa` | Exit 0 after a 60-second host memory wait at 128 MB |

The expected resource order is retained source holder, ordinary Cargo work scheduling and host admission, compiler lane, approved dependency preparation, immutable graph admission, compiler check, and strict held-source verification. The scheduler sizes Cargo using its current policy and measured lineage. The earlier admitted production Cargo request was approximately 6.6 GB. This check has no measured capacity receipt. The private command accepts `--jobs N` before `--resume-cut` to constrain Cargo jobs.

No release source capture, Cargo check, install, or publication was run in this slice. Qualification still requires one admitted check on the parent-selected retained authority. The separate 128 MB admission source read recorded host swap pressure during its wait.
