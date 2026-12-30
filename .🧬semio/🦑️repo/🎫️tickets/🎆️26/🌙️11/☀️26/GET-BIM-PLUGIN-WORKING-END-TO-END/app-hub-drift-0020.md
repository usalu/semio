# App definition and Hub drift, 00:20

App ah base `948a6bc315556148da12d3dbed7562e20708835fbefecada7927a7dbaafbe186`; ah proposed `7fd48eddf390e2e5d94c586ec0ed244b9183bf9778c48bbeb57f6cafc69efff7`; current live `5d2fbe163212f77bbd6e8208f5d11e0bc591bd35c810132abff649d39e61220b`; NEXT `d09f5e8f718f558d2ef92c8a3ecbd04d06c19674371dbc276bc55bb62c3d3664`; reconciled proposed `db497c26177b484b5921b1d1287e77cd75a4bf36dbc28ebd0cffa3bb1f222514`.

The retained exact base differs from live by the owner-added vector picture limit method. The staged intent adds the optional help field. Retain the current file and add that field as below; the live vector method and utility groups remain. Recheck all hashes and actual native stage custody before use. This is a proposed diff only; no compile was run.

```diff
--- current-live/🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧬️app-definition/🦀️.rs
+++ proposed/🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧬️app-definition/🦀️.rs
@@ -119,6 +119,10 @@
     #[serde(default)]
     #[value(default)]
     pub tutorials: Vec<TutorialDefinition>,
+    /// 📖️ The help pages this app authors; declaring them adds the help key and lists every command in the shortcut overview — see [`help::HelpDefinition`].
+    #[serde(default, skip_serializing_if = "Option::is_none")]
+    #[value(default, skip_serializing_if = "Option::is_none")]
+    pub help: Option<help::HelpDefinition>,
     /// 🗨️ The modal form dialogs this app can open via `Effect::OpenDialog`.
     #[serde(default)]
     #[value(default)]
```

Hub retained `4aa805083e0b82bdfd0173b6407a6ed2a7abf9cb40878ad8cd99d831c438fa49`; current `ff86bf1e68effcfb74f5f0ab96a74d09e9390ec2730dc02370f69e7c5e7374af`, mtime UTC 2026-12-29T21:01:13.307879+00:00; entries 5299 to 5290; 5 added, 14 removed, 12 changed.
Added: semio-s-artifact-block-5d-editor-state@0.1.0 [local], semio-s-artifact-puzzle-2d-mutation-core@0.1.0 [local], semio-s-artifact-puzzle-2d-owned-json@0.1.0 [local], semio-s-artifact-puzzle-5d-geometry-import@0.1.0 [local], semio-s-artifact-trinity-rewriting-text-opcodes@0.1.0 [local]
Removed: semio-hub-norm@0.1.0 [local], semio-hub-norm-component@0.1.0 [local], semio-hub-norm-din16798-editor@0.1.0 [local], semio-hub-norm-din16798-viewer@0.1.0 [local], semio-hub-norm-din4108-editor@0.1.0 [local], semio-hub-norm-din4108-viewer@0.1.0 [local], semio-hub-norm-eurocode-en1997-editor@0.1.0 [local], semio-hub-norm-eurocode-en1997-viewer@0.1.0 [local], semio-hub-norm-eurocode-en1998-editor@0.1.0 [local], semio-hub-norm-eurocode-en1998-viewer@0.1.0 [local], semio-hub-norm-iso16757-editor@0.1.0 [local], semio-hub-norm-iso16757-viewer@0.1.0 [local], semio-hub-norm-vdi3805-editor@0.1.0 [local], semio-hub-norm-vdi3805-viewer@0.1.0 [local]
Changed: semio-os-store-engine-derived@0.1.0 [local], semio-plugin-interpreter-imports@0.1.0 [local], semio-plugin-interpreter-runtime@0.1.0 [local], semio-s-artifact-block-5d-editor@0.1.0 [local], semio-s-artifact-block-5d-schema@0.1.0 [local], semio-s-artifact-energy-model-mut-boundary@0.1.0 [local], semio-s-artifact-energy-model-mut-surface@0.1.0 [local], semio-s-artifact-energy-model-native-mutations-lifecycle@0.1.0 [local], semio-s-artifact-puzzle-2d-mutations@0.1.0 [local], semio-s-artifact-puzzle-2d-text-inverse@0.1.0 [local], semio-s-artifact-puzzle-5d-puzzle5d@0.1.0 [local], semio-s-artifact-trinity-rewriting-model@0.1.0 [local]
- semio-os-store-engine-derived@0.1.0: dependencies added []; removed ['semio-framework-replication-ids']; other fields [].
- semio-plugin-interpreter-imports@0.1.0: dependencies added ['semio-os-kernel']; removed ['semio-os-identity', 'semio-os-vcs-entity-identity']; other fields [].
- semio-plugin-interpreter-runtime@0.1.0: dependencies added ['semio-os-kernel']; removed ['semio-os-channel', 'semio-os-identity', 'semio-os-vcs-entity-identity']; other fields [].
- semio-s-artifact-block-5d-editor@0.1.0: dependencies added ['semio-s-artifact-block-5d-editor-state']; removed []; other fields [].
- semio-s-artifact-block-5d-schema@0.1.0: dependencies added ['semio-s-artifact-block-5d-mut-grip-kinds', 'semio-s-artifact-block-5d-mut-grips', 'semio-s-artifact-block-5d-mut-meta', 'semio-s-artifact-block-5d-mut-part-kind', 'semio-s-artifact-block-5d-mut-representations', 'semio-s-artifact-block-5d-mut-representations-2']; removed []; other fields [].
- semio-s-artifact-energy-model-mut-boundary@0.1.0: dependencies added []; removed ['semio-s-artifact-energy-model-native-mutations-lifecycle']; other fields [].
- semio-s-artifact-energy-model-mut-surface@0.1.0: dependencies added []; removed ['semio-s-plugin-energy-engine-geometry']; other fields [].
- semio-s-artifact-energy-model-native-mutations-lifecycle@0.1.0: dependencies added []; removed ['semio-framework-value-snapshot-projection']; other fields [].
- semio-s-artifact-puzzle-2d-mutations@0.1.0: dependencies added ['semio-s-artifact-puzzle-2d-mutation-core']; removed []; other fields [].
- semio-s-artifact-puzzle-2d-text-inverse@0.1.0: dependencies added ['semio-s-artifact-puzzle-2d-owned-json']; removed []; other fields [].
- semio-s-artifact-puzzle-5d-puzzle5d@0.1.0: dependencies added ['semio-s-artifact-puzzle-5d-geometry-import']; removed []; other fields [].
- semio-s-artifact-trinity-rewriting-model@0.1.0: dependencies added ['semio-s-artifact-trinity-rewriting-text-opcodes']; removed []; other fields [].
