# Release supersede browser-case audit

The static-site supersede target checks the currently shown program's history projection and, when needed, the handle's history; any nonzero editCount is at risk. Import Document obtains the file first, then awaits supersedeGate.allow() before import. The archive-copy release case edits the original before that action, so it now waits for the English “Save this document first?” alertdialog, presses Escape, confirms the edited node remains, chooses the same archive again and explicitly clicks “Continue without saving” before its existing copy/identity/reload assertions. No conditional isVisible race is used for this decision.

The DocumentLibrary New and catalog Open routes used by the independent-documents cases go through their own browser catalog and publication/attachment ports, not this supersede gate; those test actions were left unchanged. Import Graph is an in-document command rather than the document replacement flow. ShellHost's separate openKeptFile and newDocument helpers do use the gate, but the tested library controls use the page-owned DocumentLibrary route.

The release suite parsed successfully with the TypeScript parser in 20261228T152307060Z-48627-dyfsi1. No candidate browser run was performed; the actual edited-document prompt, Escape and continuation still require candidate browser acceptance.
