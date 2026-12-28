# Dependency cache disk recovery

The supported finalized-generation selector is `repo cache gc --area=dependencies --dry-run`. It completed and reported zero targets and zero reclaimable bytes in run `20261228T034026919Z-54342-qfuneh`. The current cache has six finalized scope generations and four retained-unready capsules. This audit established no safely reclaimable generation or capsule.

## Supported owner paths and command mismatch

- The disk-recovery schema maps its logical writer ID `dependency-generations` to the CLI area `dependencies`. The cache ledger registers a managed `dependencies` image partition at `b/d`. It contains no CLI area named `dependency-generations`. The CLI rejected that area for a GC dry run in `20261228T033819123Z-47928-udv59w`.
- The supported CLI collector routes through `collectUnpinnedDependencyGenerationsV1`, with a shared native image read lease and a per-generation exclusive pin when actually removing data. Its planner selects finalized generation names and removal tombstones. An independent invocation of the owner's read-only generation inspector returned empty candidates and tombstones, six kept, and pressure true in `20261228T033953291Z-52640-6letlz`.
- Worker-status `clear-plan dependency-generations` bypasses CLI GC and uses that finalized-generation inspector. Its delegated clear originally used the invalid `repo cache gc --area=dependency-generations` spelling. A concurrent worker corrected that selector to `dependencies`.
- The four retained-unready capsules belong to the separate owner protocol used by `repo run workspace:setup`. Its retirement driver requires fresh binding/reference evidence, capsule and original-slot pins, and canonical ownership metadata. The routine setup fast path returns early for a sealed current store. Setup was not launched as part of this audit.

Source boundaries are repo library disk recovery `🧹️disk-recovery/🧬️schema/🔣️.json:84`, cache ledger `🧾️ledger/🔣️policy.json`, cache command `🧹️cache-gc/⌨️command/🟦️.ts:385`, worker status `👷️worker-status/💽️storage/🟨️.mjs:293,329,375`, dependency owner `📤️publication/🟦️.ts:228,297`, and its `⚙️setup/🟦️.ts:39`.

## Local ownership facts

| Scope | Current finalized generation prefix |
| --- | --- |
| Root | `f4eb3a16090845f019ef` |
| S | `3be6fbfb880d37b5531a` |
| Hub | `fd015ffa9105cb2a7f55` |
| Teaching | `e5ece67e42e241c88e62` |
| Semio Tech | `0c4e9f79b33ba9c79163` |
| Mit Bestand | `db4f8411f8d9bbd3eb97` |

Every finalized directory occurs in a current scope pointer. The capsule directories `.p1937492c`, `.p89c149c7`, `.pb63aa79e`, and `.pcb5998b6` each have intent, payload and receipt roles. Each original slot is absent and none of those original digests is a current pointer target. Each intent has `inactivityProved:false` and each receipt has `deletePayload:false`. Their directory mtimes fall on December 27 around 00:08 local time. Their age and absence from the finalized-generation inspector do not prove immediate safe recovery.

Metadata-only samples found some distinct file inodes with a single link, and repeated inode identity for a React package file resolved in multiple finalized trees. APFS shared clone extents and store/image compaction still determine physical host relief. The supplied 13.38 GiB apparent total cannot be used as reclaimable host capacity. The current dry run reported the host 11.50 GiB below its 41.00 GiB reserve and zero collectible entries under the dependency selector.

## Worker-status delegation regression

The dispatch regression spawns a fake repo command and compares the complete received arguments against both the language-neutral storage fixture and the command independently read from the disk recovery writer schema using the external runtime's strict assertions. A preloaded process-only substitution restored the old selector and failed with the exact argument mismatch in `20261228T034217765Z-60594-r1m1xt`. The real current target mapping passed in `20261228T034206385Z-59878-b9tn78`. No cache deletion occurred.
