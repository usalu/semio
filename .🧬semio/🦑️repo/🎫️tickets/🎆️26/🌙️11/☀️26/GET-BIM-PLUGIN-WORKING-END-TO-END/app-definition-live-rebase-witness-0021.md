# App definition witnessed rebase

## `🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧬️app-definition/🦀️.rs`

Plan ah prior live SHA-256 `948a6bc315556148da12d3dbed7562e20708835fbefecada7927a7dbaafbe186`; current live SHA-256 `5d2fbe163212f77bbd6e8208f5d11e0bc591bd35c810132abff649d39e61220b`; plan ah proposed SHA-256 `7fd48eddf390e2e5d94c586ec0ed244b9183bf9778c48bbeb57f6cafc69efff7`; current NEXT SHA-256 `d09f5e8f718f558d2ef92c8a3ecbd04d06c19674371dbc276bc55bb62c3d3664`; new proposed SHA-256 `db497c26177b484b5921b1d1287e77cd75a4bf36dbc28ebd0cffa3bb1f222514`.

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
