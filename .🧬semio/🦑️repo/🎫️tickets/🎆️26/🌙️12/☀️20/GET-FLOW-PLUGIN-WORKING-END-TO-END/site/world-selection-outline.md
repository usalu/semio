# Retained mixed-preview selection outline

World3d now carries optional selectionOutlineJson through the retained selectionOutline lane (framework.scene.world3d.selectionOutline). Its generic document schema is 🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌳️selection-outline/🧬️.json. Rust scene wire, split/reassembly tables, TypeScript scene and lane declarations, and the shared world lane fixture carry the same field. The lane is retained and uses the ordinary hashed spine rather than an ephemeral overlay.

The Flow world preview derives visible interaction targets from its emitted geometry instances and drawing planes, then passes them through the same localized outline builder as the drawing preview. Duplicate targets collapse, selected rows use the live graph selection, and the page contract remains the drawing preview's existing contract. Its mixed instance/plane producer fixture and Rust regression are in the preview outline module.

Validation: the world lane fixture first failed because the new lane was missing. After implementation, Bun run 20261226T171631547Z-25447-i8c4ay passed four tests and 37 assertions, including AJV validation and negative schema cases. Rust producer and lane tests have not been compiled or run because the coordinator's native Cargo session was already running. Browser rendering and its end-to-end verification are owned separately.
