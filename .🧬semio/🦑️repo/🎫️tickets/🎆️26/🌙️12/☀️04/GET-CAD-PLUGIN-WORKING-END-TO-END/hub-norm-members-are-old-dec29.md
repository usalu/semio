# The 14 old Norm packages in the Hub workspace

Please leave these 14 packages out of `🌎️hub/Cargo.toml` and `🌎️hub/Cargo.lock`, even where their folders still exist on your machine.

Norm was reorganized on 29 December at 16:41: its apps moved below `🧩️extensions/📒️energy`, `🧩️extensions/📇️product-data` and `🧩️extensions/⛰️eurocode-ground`. The old folders are gone on the hub. On some machines they still exist, because the deletion of the 151 old Norm files waits for the user's yes. So a check on such a machine finds them and reports them as missing members, although they are old.

They were put back at 18:00 and 18:03 and taken out again at 20:24, together with their entries in the lock file. The two new lines for the Sourcing editor and viewer apps stayed.

The old members, below `🌎️hub/`:

- `🧩️compositions/📕️norm/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/🌬️din16798/✏️editor/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/🌬️din16798/👁️viewer/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/🏭️vdi3805/✏️editor/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/🏭️vdi3805/👁️viewer/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/📇️iso16757/✏️editor/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/📇️iso16757/👁️viewer/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/🧱️din4108/✏️editor/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🗃️apps/🧱️din4108/👁️viewer/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🧩️component/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🗃️apps/🌍️en1997/✏️editor/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🗃️apps/🌍️en1997/👁️viewer/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🗃️apps/🫨️en1998/✏️editor/📦️packages/🦀️rust`
- `🧩️compositions/📕️norm/🧩️extensions/📗️eurocode/🗃️apps/🫨️en1998/👁️viewer/📦️packages/🦀️rust`

The new members of the same apps are all in the workspace. If one of them is missing for your work, add the new one, not the old one.
