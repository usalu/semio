# Dated ticket lookup and chronological search

The Rust and Go GraphQL executors route `ticket(year, month, day, slug)` to an exact repository lookup. A filesystem context validates the identifier and physical ancestry, checks the spelling and visibility of the addressed directory components, then opens at most one ticket document. Its nullable result matches the previous date-filtered collection for missing, corrupt and excluded documents. Recording contexts select the first matching row without materialising a collection. The execution engines retain their existing handling of partial dates and query contexts that only supply the collection method.

Ticket collection traversal excludes hidden and configured ignored directories. It also stops descending once it finds a ticket manifest. The exact lookup applies those rules to the requested path and checks the spelling returned by directory metadata, including on case-insensitive hosts.

Go `FindBySlug` and `Latest` traverse years, months and days from newest to oldest and finish with the first readable match. They skip earlier dates after finding a match. Slug lookup opens only documents whose full slug or leaf name matches. Same-day slug lookup preserves the reverse directory traversal order, while `Latest` preserves descending full-slug order.

## Conformance

- The shared dated fixture covers 11 requests including two valid documents, filename case, malformed JSON, unknown slugs, skipped directories, an intermediate ticket manifest, traversal and an invalid date. The Go test checks the exact document reads per request. Both repository tests compare their results with the collection method.
- GraphQL.js 17.0.2 produced the same 11 response payloads from the shared dated fixture. The separate chronological fixture matched an independently sorted JavaScript reference for the latest ticket and all four slug queries.
- The Go chronological suite verifies that a corrupt newer match falls through, that a missing slug opens no documents and that a valid result stops the scan. The working-directory lifecycle coverage uses a physical temporary root on macOS.
- The Go native suites passed 130 GraphQL tests and subtests and 71 ticket tests and subtests. One existing ticket case was skipped by its own guard.
- The Rust GraphQL executor passed 13 tests. The Rust production filesystem context passed all three tests, including the dated lookup fixture and the incomplete-date compatibility case.
