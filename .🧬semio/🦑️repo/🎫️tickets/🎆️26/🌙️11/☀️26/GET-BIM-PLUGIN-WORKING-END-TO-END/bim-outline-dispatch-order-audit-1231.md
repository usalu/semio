# Outline page dispatch and publication ordering audit

The r07 outline object is pinned by review SHA-256 `a2ff6304b80b3abf2077ea013ff586c4bca0a17047c31ea0583880dd0d44a199` and object `4aec834e06eebcb81b75ce47d199b281ddde2b678f3195f6561ab2353d7b6fb3`. Its Promise callback treats fulfillment as success; see [the controlled stale-page audit](bim-outline-stale-page-audit-1231.md). This trace examined current framework source below, which r07 itself does not pin. The SHA-256 values bind the observation to those exact live files; equality with the source used by an installed build has not been established.

## Host path and ordering

Canvas2d scene dispatch returns the result of its onAction; the interpreter surface bridge and window wrapper return it through to ShellHost. Shell actions return the InputOutcome Promise. `bimOutlinePage` is not in LINE_TURNS, whose explicit members are engagement actions. The normal program dispatch does acquire the runtime commit hold for person input, assuming the usual plugin handle and no cancellation-target exception. The concrete runtime supplies a per-instance hold and admits queued holds in order. This orders those host inputs while their holds are held; it is not evidence that every possible producer uses that hold or that different hosts share it.

Program dispatch awaits invoke, host effects, and operation settlement before releasing the hold. However, when a started operation has no confirmed settlement, it releases the hold and fulfills with a refused `completion-unconfirmed` outcome. The settlement waiter can return null. Consequently, simple Promise fulfillment is not a durable-application receipt; moreover the outline fulfillment callback does not distinguish the outcome. The source does not establish that the specific outline-page operation can reach this unconfirmed branch, nor does it demonstrate actual reordering of its publications. For the no-started-operation path, this audit has not established the point at which the transient publication becomes durable relative to invoke returning. Do not rely on serializing page dispatches by fulfillment alone as a proven fix.

## Available ownership signals

The host window mount registry creates a new symbol for a mount and captureWindowMountV1 compares the captured symbol with the current registry. Input-funnel has window-current checks for classified local inputs, and these protect relevant host-side admission/effects. The symbol is host-local; this trace found no evidence it is carried to or compared at the backend transient-publication boundary. It identifies a mount, not the current outline anchor within a continuing mount.

Retained job context includes canonical base revision and captured window configuration/transient generations. These are useful snapshot identity candidates, but their presence in a captured context is not itself a comparison against the live authoritative window at the moment the page transient is published. The existing outline transient generation is assigned at execution, so it orders completed writes rather than representing the UI anchor epoch. The exact publication frontier and a check tying the live window mount and current rendered anchor to that frontier remain unproven. A safe next investigation should follow the page result from guest invocation through transient merge/publication and identify both its live owner and any same-boundary freshness comparison, including close/reopen and independent-window cases.

## Inspected live source pins

Paths are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`; hashes are SHA-256 and are not assertions about installed build inputs.

- `📐️Canvas2dHost/🔶️scene/🟦️.tsx`: `2ef25632a48419a5dad0c217a31afc6e920580025dbc97186b437e395a46623a`
- `🗣️Interpreter/🔌️surface-bridge/🟦️.tsx`: `6f38a5c1ae0b22e1cea5054813e63c421c47c920b1aed112f5c27a0e8da64dd5`
- `🗣️Interpreter/🟦️.tsx`: `1a183782c2c42cbd49e82f267300cd898dfc54e360e89f64df5009d69bad2f39`
- `🚦️input-order/🟦️.ts`: `9e7675248f8bfe4c78da21068f155497033ed49abb79066167e81420dc11bc39`
- `🏛️ShellHost/🖱️shell-actions/🟦️.ts`: `a5a73509cc5789399a69854ace5e6994cac0aba33df3b24e666c79418c2b8599`
- `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts`: `83904c271b2869b8916e6f7df5815447b2939decca35ce648edb0d4e06bc3198`
- `🏛️ShellHost/🏁️operation-settle/🟦️.ts`: `9e6eab350d229d536cfcd3d1f7d6ea19faaf0ee03298d58ed214cb746dae3fe1`
- `🔌️PluginRuntime/🤫️commit-order/🟦️.ts`: `c308a2a28011e31ed41b1a19690b66211368cb8acad4f0eaf94383dee8ac88a1`
- `🏛️ShellHost/⌨️window-scope/mount.ts`: `e36fc6c91520df434bd9f5c854e1d9eacb619210b614413757c745b3ee6eb58c`

This was source inspection only; no new native or browser run, source change, or release selection change was made.
