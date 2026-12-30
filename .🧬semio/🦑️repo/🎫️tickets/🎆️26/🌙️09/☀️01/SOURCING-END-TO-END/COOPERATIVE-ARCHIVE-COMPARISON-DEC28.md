# Cooperative archive comparison — December 28

The import outcome now compares canonical document archives cooperatively. Both archives retain the existing fixed authority and canonical field preparation; the synchronous API and DataView range comparison remain in use. Archives up to 4 MiB use the synchronous prepared comparison without a task yield. Larger inputs compare at most 4 MiB of payload bytes per slice and yield to the event loop between slices. The owning import signal is checked before work and after each yield, and cancelled or stale imports do not issue an outcome notice.

The language-neutral archive-slices fixture covers a small comparison without yielding, a late mismatch after a yield, and cancellation between slices. Buffer comparison of independently encoded archives is the third-party byte oracle for non-cancelled rows. Existing canonical field cases also check cooperative parity. An import-outcome test checks cancellation before the current archive is read.

Validation via light repo tools: the Bun import-outcome suite passed 22 tests; the document-file-open Vitest suite passed 23 tests. No native compiler was started.

Preparation still performs the existing synchronous metadata encoding and validation; slicing bounds the byte comparison itself.
