# Flow document transfer audit

The shell intercepts Export Document and Import Document through `🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts`. The document transfer scope reads the active document archive from the owning actor or plugin, downloads one `.semio-archive`, and imports a picked archive into a new instance of the focused program with bounded reads, progress, cancellation and error notices. This is a source-level transfer route for local Flow documents.

The original release acceptance case `g` exported and imported in the same profile. The updated case creates a new Flow document, exports the finished graph and imports the actual archive into a fresh browser context. It checks node identities, wires, evaluated outputs, and the stored identity after reopening. The scenario still needs a built release. The harness dry run exercises source labels and stand-in page helpers.

## Imported primary and reload

Archive import creates and loads a new instance. `publishOpenedProgram` adopts it as standalone primary and its retirement callback persists the predecessor. The source does not establish that the imported instance will reopen automatically after a reload. File Save calls `saveDocument` to admit the focused document to the local catalog. Rename Document calls the same save function before showing its name field. Acceptance now uses Rename Document to keep and name the imported copy, reloads without forcing the demo, and opens the stored identity through Recent Documents.
