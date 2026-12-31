# Draw vector and portable catalog type contracts

Draw vector paint now narrows gradient stops to the three gradient kinds and excludes solid/pattern fills. The portable picker uses the current stored-ZIP and GLB framing APIs, reads source blobs in at most 64 KiB slices with cancellation and progress, and materializes at most the existing 3 MiB archive limit once for canonical ZIP CRC and header validation before staging any member. The restored neutral fixtures exercise bounded reads and 3D/5D member binding; AJV checks the actual picker output contract, and fflate independently checks archive contents.

Targeted TypeScript checking passes for both production files and both tests. Focused Bun tests pass: one vector paint test and nine portable catalog tests (37 assertions total). No whole-project TypeScript run was repeated.

## Files

- [🧵️vector/🟦️.ts](../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🟦️.ts)
- [🧵️vector/gradient-narrowing.test.ts](../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/gradient-narrowing.test.ts)
- [🎒️portable-catalog/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/🟦️.ts)
- [🎒️portable-catalog/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/🟦️.test.ts)
- [🎒️portable-catalog/bounded-read.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/bounded-read.json)
- [🎒️portable-catalog/member-bindings.json](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/member-bindings.json)
