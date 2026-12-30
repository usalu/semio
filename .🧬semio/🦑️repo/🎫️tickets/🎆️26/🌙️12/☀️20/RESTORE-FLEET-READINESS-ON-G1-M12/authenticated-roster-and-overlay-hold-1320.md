# Authenticated roster comparison and candidate queue hold

The scoped, authenticated g1-server mesh read returned complete bytes for four fleet-readiness files. Independent hashing found that the peer's readiness command, roster-policy reader and roster-policy schema each match the archived worker branch and differ from this checkout. The roster helper matches this checkout. No returned bytes were written into the worktree.

| File | Peer SHA-256 | Local comparison |
|---|---|---|
| Fleet readiness command | `1d9e688aac70dd8c21cf2fb9655b99fb9f8c71d0d1d85ec6c1d0a5a298ffdb4e` | Differs |
| Roster-policy reader | `7b533b03e951008aa6925229203930652e062a431f5e00911ce56220c99cf411` | Differs |
| Roster-policy schema | `b65f452e04ecf94c44930de91e36634ba7a3e306b1ad8cf70a1ac1a6513ff000` | Differs |
| Roster helper | `165fe56eb9c636c4a6760f2be250a2b95fe3045976222888b6c24f93ce702c8e` | Matches |

The archived command invokes `store_gate::read_bounded`. A second authenticated mesh read traced the peer implementation through `read_observed` to the Store gate schema. Its observed deadline is **5,000 ms**. The local command instead passes the fallible roster-specific deadline into `read_with_deadline`, and the local roster schema supplies **15,000 ms**. The local Store gate separately retains a 5,000 ms default. Replacing the roster reader alone would leave incompatible command and schema contracts. Changing the effective deadline requires a coordinated, reviewed choice on the authorized source cut. The [archived compatibility check](archived-roster-conflict-1316.md) independently verifies that the observed peer schema cannot satisfy the current candidate's roster-specific guard.

The authenticated file observations cover the peer working files and do not establish an accepted journal cut or a currently running binary's embedded policy.

- Four-file mesh byte readback `20261227T131849745Z-82129-dnrjem`, receipt SHA-256 `69df2228115d57104a1bdb59170bd673fae1976803c6a5d4b54843290ee92d82`.
- Peer deadline ownership readback `20261227T132007970Z-90012-y8s4u3`, receipt SHA-256 `95dadefb9fab3c16e86279777af6df301d5ccea82b8cafa9da08af0f3d8c6bf9`.
- Local deadline and command reads `20261227T132026354Z-91762-fcjym4` and `20261227T132034015Z-92485-na7wl1`.

## Candidate-only protection

The exact native overlay intersects four rows of the saved held queue. Three already match the current exclusion scope. For the fourth, the fleet-status worker reader's `Cargo.toml`, the current bytes match both held event variants and the archived Git blob. The candidate would change those bytes. The private proposed exclusion `g1-m12-native-overlay-proposed-queue-exclusion-1315.json` binds that path, the exact queued event, current index, overlay and existing exclusion digest. Its authorization field is false, and the original 2,545-name list remains in force. Independent Node verification checked the original list, unique candidate addition, private inode mode, exact queued bytes and digest. Creation `20261227T131737159Z-74907-vingzh`, receipt SHA-256 `b87c8b9ad14ad774985700d5c50ef2a945daf781b4a9c0890b8f27498c65c587`, independent verification `20261227T131804213Z-77813-y0enpw`.

No candidate was applied. No live hold, fleet worker, Git ref or queue event changed.

## Current hold and accepted-state reference

A bounded fresh read confirmed deliberate sync-off, unchanged recovery marker and published g1-m12 journal head, and absent verified-source timestamp. The sampled daemon was PID 8288. Run `20261227T132207314Z-2940-2fqy1g`. Its status is an owner observation. No drained-writer capability was obtained. The scheduler sample still excluded g1-m12 and the disk warden was hard at 12,315,168,768 bytes free.

The [durable acceptance reference](accepted-reference-store.md) now records exact signed checkpoint digest, signer, group, owner generation, roster epoch, nonce and replay reservation in a local scratch database. Ten synthetic signed cases passed, a separate process advanced the existing reference, and two processes racing the same predecessor produced one winner. The independent database read confirmed the committed current revision and the retained losing reservation. The reference does not supply the production authorized issuer, owner fence or anti-rollback anchor. It was never connected to the live daemon or installer.

The 13:24 UTC mounted inventory listed 106 directory entries and the same four canonical Darwin ARM64 publication manifests. The newest `be2ef157ec127a1a` generation remained withdrawn and `fb1d489bee6b1ff4` remained the sole promoted generation. None of the four manifest objects had a top-level qualification, source cut or signature field. Run `20261227T132405179Z-14326-qoxh2y`. The current g1-server `attest.json` observation, run `20261227T132344317Z-12395-z3meqr`, had wall time `1798377806009` and SHA-256 `9cdb94dc705cbfb512e08cee2bdda2716b342ba0becbdb0803d0d5cbbcd300f0`. It exposed no top-level authentication or cut field, and does not establish an accepted cut. A qualified native release remains unavailable in the observed scope.

The [abrupt-process acceptance test](accepted-reference-crash.md) killed only its dedicated scratch child at three transaction boundaries. The two deaths before acceptance COMMIT left no accepted checkpoint and retained the unused replay reservation. Death after acceptance COMMIT retained the coupled acceptance and consumed reservation. Reopened SQLite databases passed actual signed resume and replay checks and independent read-only validation. These are local process-death tests. A protected live issuer, anti-rollback anchor and writer fence remain absent.

The 13:26 UTC scheduler still reported 15 workers, zero g1-m12 registrations and zero retained-lane advertisements. The local governor remained in hard disk pressure with 12,263,432,192 bytes free. No current source or service was changed.
