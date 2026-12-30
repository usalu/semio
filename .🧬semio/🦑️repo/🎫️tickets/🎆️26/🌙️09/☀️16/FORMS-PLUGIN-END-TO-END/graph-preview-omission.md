# Explicit Graph omission in a scoped preview

The omission policy accepts an explicit allowGraphOmission flag, default false. An editor-only declaration omits Graph only when that flag is true; absent engine declarations and editor,graph always retain it. The preview coordinator owns mapping SEMIO_SITE_PREVIEW=1 to the flag. Existing site declarations and default delivery are unchanged.

The graph WASM binding uses the existing refusal path when omitted. The omitted Graph index reexports the real source barrel and replaces only NodeGraphHost with a typed role=status host, localized for explicitly selected English or German; it waits for a supported language rather than assuming one. This preserves shared exports such as TextEditor’s useClient.

The neutral policy fixture and Rollup tests first failed for the missing Graph omission (20261227T043417109Z-99501-jkiegy). Eleven tests passed after implementation (20261227T043848524Z-11245-2q8s3r), including actual binding code, a host override with shared-barrel exports, selected/default policy and a lightweight Vite link of the real Graph source barrel with other imports externalized. This does not claim a complete site build or browser journey.
