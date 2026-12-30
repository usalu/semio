# Staffage preview accessibility

The decorative drawing is hidden from assistive technology while loading and error notices remain exposed. Rendering failures reset when the asset or preview settings change. A language-agnostic scenario and Testing Library test cover the accessibility boundary.

The preview-liveness suite passed all nine tests using the authorized native Vitest fallback. The repo test-file operation remained pending and was cancelled; blocker g1-m03-411 records the fleet issue.

## Narrow-screen controls

A Chromium baseline audit at 375×667 found no document-wide overflow on asset detail or playground, but playground length, depth, and search inputs were 18 pixels high. Phone and coarse-pointer styles now give text and range inputs and checkbox labels a 44-pixel minimum height; editable text and selects use 16-pixel text. A language-agnostic feature and Testing Library test cover keyboard editing and checkbox-label activation. The component test passed through the authorized native Vitest fallback. Candidate browser verification is pending.

## Overview hit test

Chromium confirmed that the Agave link belongs to the inert and aria-hidden All assets background pane while the overview is active. The link opens successfully after navigating to All assets. The unneeded frieze pointer change and its test were removed.
