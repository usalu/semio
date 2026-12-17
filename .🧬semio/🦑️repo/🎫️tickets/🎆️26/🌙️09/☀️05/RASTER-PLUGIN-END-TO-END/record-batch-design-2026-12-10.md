# Bounded Raw Record Receiving

Fresh edited Viewer diagnostics `20261210T222124166Z-40023-439nvx` and `20261210T222255169Z-44015-oxyzor` saw real inverse work advancing one raw Record byte per funded call: depth 7, copy 56/57, work 2, reaching at least 16,384 one-byte samples before the no-progress deadline. The parent archive is approximately 1 MiB and its edited operation approximately 2 MiB.

The operation cursor now advertises a batch only during raw Record phase 4 and delegates to the existing multi-action receiver under its actual effect grant and work. Hydration uses a sliced receiving scope for that phase, with the exact next-action invocation floor, up to 16 KiB additional copy and 49,152 work units; allocation and token boundaries retain their original demand checks, and checkpoints occur between actions. Other phases and low-fuel paths retain exact funding. If a batch callback receives no usable work, the cursor defers the next call to the existing exact single-action path. Optional admitted-wire position is exposed for a separately owned progress witness.

The 256-byte neutral Rust fixture and native regression exercise real cursor batching, receipt bounds, output equality, and one-action deferral. Independent SQLite validated fixture length and conservative budget in `20261210T222719309Z-49667-hfe443`; eight exploratory budget vectors passed `20261210T222058038Z-38854-qhb4fa`. No Cargo or browser run was started by this task; focused native compilation, the final current source cut, and a fresh Viewer round-trip are required before claiming success.

## Host funding evidence

The 5073 op 21 capture reported archive fuel 49,999,788 at fault. Its final window of ladder trails reported roughly 49,999,626–49,999,983 and an item quantum of 64. One late exact receiving sample recorded copy stock 15,907,727 and Work stock 992,261. These figures support the availability of retained Source stock and outer ladder fuel. The sample records the old exact 56–57 copy-byte and two-Work quote. It cannot supply the adaptive callback grant or the broader turn quantum.

The current quote uses the indivisible action floor and half of the live quantum, capped by the requested slice. Callback Work is capped at 49,152 after the invocation charge. Record processing requires at least 64 residual Work before each additional action, so a barely funded batch may still receive a single action. The existing native test supplies a generous effect grant and cannot establish the browser host grant. The queued real edited Viewer round trip is the end-to-end acceptance. Its diagnostic retry will inspect adapted receiving quotes if the interactive test fails.

The isolated watchdog policy verified both stall watches in `20261210T224842035Z-12235-62aime`. The current complete Ladder package regression is queued separately.
