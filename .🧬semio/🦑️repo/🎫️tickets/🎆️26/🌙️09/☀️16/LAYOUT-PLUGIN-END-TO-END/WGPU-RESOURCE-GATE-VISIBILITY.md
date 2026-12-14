# WGPU Resource Gate Visibility

Document ingress marks candidate scene surfaces before discovery; the gate examines actual decoded lane declarations and carrier shape. Missing, empty or duplicate carriers remain unresolved; inline carriers require no selected resource owner; markers require the exact document frontier to finish. Hold and sealing share the same readiness predicate. The no-scene path remains immediate and multiple inline surfaces do not conflict.

Verification: independent Node JSON oracle passed six carrier cases; rustfmt syntax passed before the final test addition. Native run `20261212T173637272Z-12046-klwhv0` compiled the edited engine and stopped on existing test-only `UiTree::apply_tree` without testkit. After the shared generator import was restored, the engine testkit introspection suite passed 10/10 in run `20261212T174249290Z-18648-4eemay`; the full WGPU surface resource suite passed 17/17 in run `20261212T174341689Z-19343-f6wpqx`.

## Changed ownership

- WGPU engine document ingress, window readiness, presented-input sealing and introspection resource probe.
- WGPU surface resource driver, exported canonical lane lookup, and frontier-law fixture.
- Engine probe regression and language-neutral carrier shape fixture.

The established testkit route is `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path <engine Cargo.toml> --package semio-ui-wgpu-engine --features testkit --lib introspection_queries::tests`; the surface package uses `--package semio-ui-wgpu-engine-surface --lib resource::`.
