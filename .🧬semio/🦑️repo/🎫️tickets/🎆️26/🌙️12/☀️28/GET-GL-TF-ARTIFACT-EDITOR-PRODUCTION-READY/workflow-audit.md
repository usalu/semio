# Workflow audit

This is the initial source audit. Scene creation and switching, scene-less node creation, and matrix translation have since been addressed. The renderer provides animation playback, as covered by the [animation review](animation-review.md). Translation clip creation and the indexed keyframe inspector are now staged. The verification status is in [the release report](release-verification.md).

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎮️commands/🦀️.rs`: the complete document command manifest exposes node, shape, light, camera and material creation, but no scene creation, animation creation, channel/keyframe creation or playback command. `🎚️properties/🦀️.rs` only edits existing animation name, sampler interpolation and channel target. A user cannot author or preview animation through this command surface.
- The same command manifest offers Add Empty Node, but `add_node` binds it to a scene only if `shown_scene(document)` exists. A document without a scene can therefore receive an unreachable node, and the manifest offers no Add Scene command. Test creating from an empty document and ensure a scene is created or the command is refused with guidance.
- The transform inspector `set_transform` converts a matrix node to TRS after decomposing it. A matrix with shear loses shear even if only translation is edited. Preserve matrix translation directly or explicitly refuse unsupported decomposition.

This audit is static; no browser, accessibility, recovery or validation runtime proof was performed.
