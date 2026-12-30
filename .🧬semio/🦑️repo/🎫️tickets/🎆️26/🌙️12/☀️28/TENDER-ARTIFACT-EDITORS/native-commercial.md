# Native Tender commercial warnings

The Rust Tendering model reads an optional nonempty `commercial` array of nonempty text. An omitted field retains the canonical existing JSON shape. Invalid types, null, empty arrays and strings, and forbidden control characters are rejected. Position edits preserve the array. The native Preview displays the original text below a localized provisional-amount warning. Positions points to the warning in Preview.

GAEB X82 and ÖNORM ONLV serialize warning strings in the verified `project.commercial` companion. CRBX uses the existing checked native companion and projects standard E1S records without separate warning text. A stale companion can preserve its independently validated warning list while values and unsupported metadata remain governed by the updated source. Standalone E1S rejects a Tender with warnings and also refuses unmodeled nonzero discounts, malformed or duplicate VAT records and incompatible nonzero price statuses on import. Native CRBX rejects duplicate companions.

An unchanged warned standards file returns its exact source bytes. Edited warned files save when the original is byte-identical to native encoder output and the edited document retains every original warning. Other edited warned standards files fail explicitly because their commercial records could be lost. Native Tendering JSON still exports the document and warnings.

The shared JSON fixture exercises Unicode, multiline text, and invalid input. Native codec suites cover all four formats and stale companion retention. Browser readers independently read the Rust X82, ONLV and CRBX outputs and recovered both original strings. Python ElementTree and zipfile verified XML structure, warning data and ZIP checksums. The full host build is tracked separately below.

Final standalone Rust verification passed 35 unit tests across Tendering, GAEB, ÖNORM and SIA. Host compilation uses the ticket's isolated target and resumes with cached dependencies after external SIGTERM.

The full native Tender host passed all 22 tests under the workspace's pinned nightly. The editor test verifies exact reuse of an unchanged foreign archive, successful revision of canonical CRBX with warnings intact, refusal of a foreign archive revision and refusal when the edited document removes the original warnings. The viewer test verifies the localized warning appears above the amounts.
