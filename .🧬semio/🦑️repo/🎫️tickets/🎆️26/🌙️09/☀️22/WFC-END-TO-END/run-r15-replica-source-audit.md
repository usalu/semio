# WFC replica source audit

Observed at approximately 18:00 UTC while the replica reported 140431 incoming and an unverified manifest. This is a point-in-time read, not a convergence guarantee. No lost source paths were identified in the requested WFC scope. An initial report that three exit fixes were absent was incorrect: each Grid2D, Grid3D and Bitmap terminal handler inspects child failure before calling the successful completion helper, faults on non-unsatisfiable exhaustion and bypasses cache dispatch. The associated native tests and portable fixture/oracle remain. Graph fill handlers retain their separate exhaustion fault checks.

- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs — monotonic step; mtime 2026-12-20T05:38:25.217Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🦀️.rs — streaming and fold; mtime 2026-12-20T16:25:38.267Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs — streamed preview tests; mtime 2026-12-20T16:26:25.129Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🦀️.rs — monotonic step; mtime 2026-12-20T12:51:43.135Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣fill/🧪️tests/🔬️unit/🦀️.rs — exhaustion regression; mtime 2026-12-20T12:52:42.557Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🌱️create-tile/📦️packages/🦀️rust/🪞️mirror/🦀️.rs — Grid2D owner split; mtime 2026-12-20T16:46:21.891Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🦀️.rs — monotonic step; mtime 2026-12-20T12:51:43.136Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/🧪️tests/🔬️unit/🦀️.rs — exhaustion regression; mtime 2026-12-20T12:52:42.557Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs — monotonic step; mtime 2026-12-20T05:38:25.219Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs — streaming and fold; mtime 2026-12-20T16:26:14.087Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs — streamed preview tests; mtime 2026-12-20T16:28:08.227Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🎯️set-slot-positions/📦️packages/🦀️rust/🪞️mirror/🦀️.rs — WFC3D owner split; mtime 2026-12-20T16:43:40.878Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs — monotonic step; mtime 2026-12-20T12:51:43.136Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🧪️tests/🔬️unit/🦀️.rs — exhaustion regression; mtime 2026-12-20T17:32:23.392Z
- ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚖️change-tile-weight/📦️packages/🦀️rust/🦀️.rs — Grid3D owner split; mtime 2026-12-20T16:46:22.197Z

The reported Grid2D build E0599 concerns RetainedFieldCursor::is_pristine. Current live preparation imports retained-clone contract, which mounts the sole field cursor through the native clone engine macro; the macro unconditionally defines that public method at 🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/⚙️engine/📋️field/🦀️.rs:19 (mtime 2026-12-20T17:49:44.261Z). The live source supports the call; the failed compiler capture was not established to have those bytes. No production source changed during this audit.
