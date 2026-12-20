# Resilience schema publication

The live resilience module reads schema.definitions.SealRolesPolicy.const, while the live schema at 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🛡️resilience/🧬️schema/🔣️.json is 36,765 bytes with SHA-256 8647ad0b17b36c53f103a1d93510880d7b207ff62ffaaf4066c35bd94e7bf182 and lacks that definition.

The latest exact-path put found across mounted origin segments is g1-server HLC 1797783780532-000000-g1-server in /Volumes/semio-store/v1/origins/g1-server/segments/000000001489.jsonl. Its blob has SHA-256 6fd335dbca05dafe0d72f4f45c42b7020d0aa101e01064e55ee4574aeffdf415 and 41,049 bytes; direct hashing verified it. It defines SealRolesPolicy.const. All 13 literal schema.definitions references in the live module exist in this blob; the old live schema misses SealRolesPolicy. This is a static shape check only. No source was changed.
