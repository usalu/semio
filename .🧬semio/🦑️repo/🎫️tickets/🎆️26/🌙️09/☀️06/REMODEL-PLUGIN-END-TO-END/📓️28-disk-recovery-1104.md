# Disk recovery read-only recheck

`df -h / /Volumes/SemioBuild` shows both APFS volumes with 5.9 GiB available; the failed private fixture admission required 8.1 GiB. No confirmed disposable ticket-owned output can supply the roughly 2.2 GiB difference. `repo leases status` showed no lease resource containing this ticket, candidate names, or test-sandbox, but absence of a repo lease is not proof of no process holder or obsolete evidence. The active 51704 pages-server explicitly serves `🗑️generated/28/resume-ui/candidate`. A concurrent dependency process holds managed images and a dependency namespace; they are not deletion candidates.

Ranked ticket-generated directory allocations from current `du -sk` (KiB, not exclusive physical APFS reclaim):

| Path under `🗑️generated` | Allocated KiB | Finding |
| --- | ---: | --- |
| `28` | 730,780 | Holds active 51704 candidate, current reports and evidence; retain. |
| `release-1226` | 436,748 | Prior audit found archive probe, verified captures and other unique evidence; retain. |
| `candidate-1227-native-8fee71-transfer-progress` | 107,016 | Previously served transfer-progress candidate; retain. |
| `candidate-1227-native-8fee71-opening-progress` | 107,012 | Superseded candidate, distinct from 51704 reference; unique functional proof/clone extent not ruled out. |
| `candidate-1227-native-8fee71` | 107,012 | Superseded candidate, distinct from 51704 reference; unique proof/clone extent not ruled out. |
| `candidate-1227-native-8fee71-ack` | 107,012 | Superseded candidate, distinct from 51704 reference; unique proof/clone extent not ruled out. |
| `candidate-1227-native-8fee71-recovery` | 107,012 | Superseded candidate, distinct from 51704 reference; unique proof/clone extent not ruled out. |
| `candidate-1227-native-9ab852` | 107,008 | Superseded candidate, distinct from 51704 reference; unique proof/clone extent not ruled out. |
| `candidate-1226-design-sources-omitted` | 104,668 | Superseded candidate, distinct from 51704 reference; unique proof/clone extent not ruled out. |

A size/name roster comparison against `28/resume-ui/candidate` found 9–13 differing or unmatched files in each of the six old candidates; same-size files were not hashed, so neither identity nor physical exclusivity is established. Six candidates total 639,724 KiB allocated, far short even assuming every block unique. The prior 0618 audit found no other objectively replaceable >1 GiB; `~/.rb/t/native`, `~/.rb/t/speed`, ongoing sessions, protected `/Volumes/SemioBuild/cut-state`, and shared store remain outside this audit. No files were removed.

## Known private tool lanes

`/Users/ueli/.rb/t` has only `native` and `speed`. `native` currently allocates 4,111,896 KiB and is the protected native incremental target. `speed/release/build` accounts for 1,999,856 KiB of the 1,999,860 KiB `speed` total (1.907 GiB). Its entries include compiled crate `.rlib`, `.rmeta`, and fingerprint files, so they are compiler outputs rather than source or unique browser evidence. `lsof -nP +D /Users/ueli/.rb/t/speed` returned no open holder at this observation; the process listing showed no active `~/.rb` Cargo/rustc command. Neither proves the lane is retired: ticket `📓️brief-2026-12-28.md` and `🐍️native-test.sh` explicitly identify it as the shared native test target. Its entire reported allocation is less than the approximately 2.2 GiB floor gap and physical APFS exclusivity is unknown. Preserve it until its active users and rebuild cost are resolved.

`/Users/ueli/.rb/o/9832/c` lists `8fee71f62341`, `.holders`, and `.locks`; the ticket recipe names that exact 8fee source cut for existing artifacts. Bounded size and holder probes on this tree timed out, so its physical size and current holders were not established; it is retained source/provenance, not identified disposable compiler output. Known `blobs` and `rm` roots contain Cargo manifests and framework/plugin source trees; `work` contains prior investigative/quality lanes; `quality-rescue`, `good`, `cut-remodel`, and `component-0032` contain recovery material or reports. Prior audit measured `work` at about 0.74 GiB and did not establish its ownership or physical reclaim. No 2.2 GiB of safely disposable, exclusively allocated output was demonstrated and no files were removed.
