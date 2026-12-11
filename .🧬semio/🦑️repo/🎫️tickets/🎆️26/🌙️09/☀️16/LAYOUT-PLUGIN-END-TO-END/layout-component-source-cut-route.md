# Layout Component Source Cut Route

The existing ticket wrapper `components-local.ts` issues a workspace invocation for the official `ComponentsScript`. To capture the current shared checkout and build the Layout browser component under one owned invocation:

```sh
SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype repo tools exec bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/components-local.ts' describe layout --profile prototype --facet browser --snapshot-sources
```

This is capture **and build**, not a capture-only command. The component driver owns compiler storage and registry admission, captures `repoRoot` through `captureCheckoutSnapshotV1`, settles the selected component workspace Cargo locks, verifies/holds the checkout and reports `[snapshot] source root … digest …` before the rooted driver executes. It can wait or fail on resource/source admission. Current prototype mode must match the requested profile. The run is not executed here.

`--snapshot-root <absolute-managed-root>` instead checks that the specified retained checkout belongs to the actual workspace, holds and verifies it, then compiles those immutable bytes. The previously successful `/Users/ueli/.lv/o/3f08/c/6f11b71b1b50` predates the new cancellation fix; passing that root cannot include the new fix. The component argument schema permits either `--snapshot-sources` or `--snapshot-root`, never both, and contains no base-cut plus per-file replacement contract. The official live capture reads the selected current tree as a whole; it does not produce a prior source cut plus only explicitly chosen changed files. Relevant concurrent edits may require retry and the resulting identity and fix bytes must be checked before interpreting the build receipt.

A separate historic capture-only example is `GET-NORM-PLUGIN-WORKING-END-TO-END/capture-release-snapshot.ts`: it uses the public capture API with strict Cargo lock settling and prints the digest/root; the Sourcing ticket has a more involved authenticated playground-entry capture. Neither is an existing Layout ticket-owned capture-only wrapper or a proven substitute for the component driver's exact selected-component lock settlement. Do not copy or mutate a sealed source tree to compose a new cut.

For a separately held full WGPU activation there is `repo dev playground layout wgpu prototype --source-cut`, but that route owns renderer/support/fonts and activation stages and can build more than the component. A component `--snapshot-root` run alone publishes its component to shared browser products and is not a prepared-cut WGPU activation; see `wgpu-large-transform-route-2026-12-09.md`. No capture, build, seal or promotion was performed for this audit.
