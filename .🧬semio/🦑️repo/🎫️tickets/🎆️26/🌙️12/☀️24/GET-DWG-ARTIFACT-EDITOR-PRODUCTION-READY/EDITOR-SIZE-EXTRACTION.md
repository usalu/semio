# Editor compilation-unit extraction

The AC1024 editor exceeded the preflight unit limits at 280,213 bytes and 4,463 lines. Its panel rendering and localized labels now belong to `semio-s-artifact-stdio-dwg-editor-panels`; the existing panel tests remain with that module. Shared property formatting, dimension inspection and the save-copy action live in editor interaction support. The editor reexports the same panel and label paths.

The preflight implementation’s `limitsReadCrateV1` and `limitsMeasureCrateV1` report: editor 221,996 bytes / 3,542 lines; panels 55,952 bytes / 868 lines; support 29,101 bytes / 644 lines. All are below 262,144 bytes / 4,000 lines. Cargo offline metadata with `--no-deps` resolves the new workspace member; `lockCheckV1` reports no findings for the DWG Cargo.toml. The DWG lock received the minimal local package and dependency entries because the approved Cargo metadata and lock-generation routes queued behind the ongoing build.

Existing panel tests remain in the new crate. A compiler or test run was not started because the native build was already admitted and the task requested no competing compiler; the admitted build must validate compilation and behavior.

The other workspace lock containing the editor, `🌎️hub/Cargo.lock`, also has the new path-package entries. `lockCheckV1` reports no DWG-related issues there; it does report unrelated glTF lock findings.
