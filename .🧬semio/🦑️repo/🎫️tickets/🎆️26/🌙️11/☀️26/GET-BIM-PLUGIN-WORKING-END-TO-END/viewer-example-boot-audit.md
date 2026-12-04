# Viewer example boot audit

The observed 6306 House Viewer rendered the Demo scene without console errors. The query parser passes `house` as the React shell default; the role is resolved independently.

`ShellHost/command-bar/scope` derives `exampleOptions` with `examplesForApp` and `appOffersRegisteredExamples`. The latter explicitly excludes a Viewer unless its app declares `setActiveExample`. `ShellHost/panel-hosting/brand` treats an empty options list as successful initial readiness, so no selected example is opened. Its input funnel also refuses an undeclared `setActiveExample` except for an Editor (`frameworkOwnsExampleSwitch`). Thus allowing the option alone cannot fix this.

The current behavior deliberately distinguishes opening an example document from editing, and Viewer boot needs an authenticated document-open or same-dialect editor-owned initialization/handoff which preserves Viewer read-only semantics. The React trace identifies the missing route but does not establish a safe TypeScript-only implementation; no product files were changed. The `documentInitialized` path for role switching already preserves a prepared/shared document, so opening an Editor example and switching role is a separate useful diagnostic, not proof of direct Viewer boot.
