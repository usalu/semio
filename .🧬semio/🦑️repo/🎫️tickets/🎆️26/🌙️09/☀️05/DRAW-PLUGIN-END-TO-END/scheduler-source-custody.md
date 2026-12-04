# Scheduler Source Custody

The component driver rebased its host scheduler manifest onto the frozen guest snapshot while the admission broker ran live TypeScript. An older frozen scheduler sent admission requests without the live schema's required emitsLink field.

The host scheduler selection now preserves its own manifest and uses the live origin as Cargo's working directory for both the spanning input declaration and compilation. Cargo configuration, source-boundary admission and scheduler source therefore share the host authority. Guest passes continue to use their frozen source root. The language-neutral fixture covers live and frozen guest roots and the TypeScript test checks the declared input.

The retained retry is already pinned to its old tool code and must be restarted by its owner to consume this change. Focused test-file execution was submitted through repo; its remote result is pending.
