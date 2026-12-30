# Browser document attachment linkage

The React renderer entry imported a browser document selector that the browser document module did not export. The selector now returns the first browser-backed folder from the active shell's unscoped document sessions and retains the original entry and runtime key. A mapped host folder or an ephemeral binding leaves the existing fallback in control.

The original test imported a missing transfer fixture. Restoring it exposed the missing export directly in run `20261227T040113879Z-50056-d19r06`. The repaired browser document suite passed all 17 tests in run `20261227T040123358Z-59674-tk5nyl`. Five attachment cases agree with SQLite's independent ordering and path boundary check. The transfer fixture covers the empty set, one transfer, two asynchronous completions and an unrelated completion.

The full React entry scan at `20261227T040123364Z-59675-m6tdwv` confirms the attachment export and pointer imports resolve. That scan found separate Tree, window and World3d linkage gaps from work arriving during the release. Separate work is tracking those gaps. The current attachment selector has no composed browser artifact verification yet.
