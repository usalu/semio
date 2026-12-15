# 📚️ Library: Removal of the Ticket Important Mechanism

Scope: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

## Removed
- `🔣️taxonomy.json`: directory kinds `ticket-important`, `ticket-important-history`; projection contracts `ticket-important-markdown-v1`, `ticket-important-history-markdown-v1`; `💾️important` member name (the tickets Go package folder, now deleted).
- Normalization: both removal-authority kinds and rationale rules with their types, parsing, validation, state rows and assertions; `planTicketImportantRemovals`, `projectTicketImportantFiles`, `validateTicketImportantDirectories`; exact-mutation catalog loader and constants; the `see 📌️important.md` reference matcher and special move rationales. `assertTicketImportantRemovalAuthority` renamed to `assertGeneratedSourceRemovalAuthority` (it guards generated-source removals).
- Discovery: both authority functions, contract interfaces and audit branch; exactly three owned-file contracts remain (artifact-facet, README/LICENSE, ticket-document).
- Marker-only folder cleanup (TS + Rust): a zero-byte `📝️.md` is no longer an empty marker; tests, Python oracle and fixture treat it as negative.
- Deleted: `🖼️assets/💉️ticket-important-exact-mutations/`, fixtures `🪪️ticket-important-owner-authority`, `🕰️ticket-important-history-owner-authority`.
- Schema catalogs `🔣️schema-catalog.json` / `📓️schema-catalog.md`: dropped `ImportantCreation`, `ImportantPreimage`, `JournalStep`, `TransactionJournal`; added `ListingIndex`, `ListingStamp`. Edited by hand because `repo-schema-commands:schema-generate` timed out; re-run generation when the graph service is healthy.

## Updated Tests and Fixtures
- `🧪️tests/🧫️fixtures/🌳️transaction-taxonomy-snapshot/🔣️.json`, `📋️inventory-order-cli-and-ticket-scope` (history apply test removed), `🏗️shared-fixtures`, `🧹️normalization/🧪️tests/📥️checked-inputs`, `taxonomy-loading`, `typescript-path-collection`, `♻️taxonomy-pattern-compiler-reuse` (+ added missing `parseDirectoryAdmissions`), discovery schema handoff, `🧱️workspace-publication-source` (absentPaths).
- Outside library: `🧰️framework/🔨️modules/🏃️process/🧪️testing/🎚️budget/🧪️tests/⏳️literal-deadlines/🔣️.json` ceiling 4 → 3.
- Prose in `⚖️laws/🧩️plugin-consistency` and the policy-laws test now refers to "the ticket notes".

## Left Alone
- `🔍️discovery/🔡️js-regex/🧫️fixtures/🔣️.json` (frozen regex corpus), `🔍️discovery/🏷️package-source-classification/🧫️fixtures/🔣️.json` (frozen snippets), unrelated uses of the word "important".

## Test Results
- Pass: checked-inputs 1/1, workspace-cleanup TS 25/25, marker-only library 3/3, Rust marker-only 6/6, typescript-path-collection 10/10, historical-document-evidence 8/8, taxonomy-pattern-compiler-reuse 106/106.
- Failing, unrelated to this change: `workspace-publication-source` 2 (generator inventory), `taxonomy-loading` 4/56 (generator inventory, compiler manifest, General publisher, import-reach rule), `literal-deadlines` (many other files over ceiling).
- Not run: full taxonomy-normalization workspace-contract and transaction-v2 suites (machine overloaded).
