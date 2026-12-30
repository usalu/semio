# Accessibility layering review

The moved `AccessibilityFindings` and `uncovered_images` are public in `page/🔭️view/♿️accessibility/🦀️.rs`; the view root publicly reexports that module. The panel and model package manifests each directly depend on page-editor-view. The index and panels import their wrapper scope with `use super::*`; verify their package wrappers continue to reexport view, and run their native checks: textual inspection alone cannot establish the exact crate wrapper and all feature combinations.

The index retains the result in `Option<Rc<AccessibilityFindings>>` and constructs it once through `accessibility_findings(snapshot)`; moving definitions does not itself relocate cache custody. Existing invalidation and revision binding remain essential and are not verified by this move. Search found no other definitions or calls of the moved scanner, and no definite further compiler error was established. No build was run.
