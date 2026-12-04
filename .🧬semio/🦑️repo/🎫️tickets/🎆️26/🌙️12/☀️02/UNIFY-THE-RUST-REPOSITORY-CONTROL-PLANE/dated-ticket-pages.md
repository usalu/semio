# Dated MCP Ticket Pages

`resources/templates/list` advertises `repo://tickets/page{?year,month,day,limit,cursor}` in Rust and Go. Read an expanded URI such as `repo://tickets/page?year=2026&month=12&limit=64`. The JSON document contains the normalized date prefix, ticket paths usable by the dated ticket command, slugs, titles, statuses, and goal IDs. Date prefixes may stop at the year, month, or day. Omit the prefix to traverse the whole collection in pages.

Pages default to 64 rows and accept up to 128. They are also bounded by the payload budget. The walker skips earlier date trees and slug branches, reads until the page and one valid lookahead row, and stops between candidates on cancellation. It passes physical ancestry and ticket document validation through the ticket aggregate. A single record larger than the response budget returns a typed error.

The cursor binds a physical repository and canonical date prefix to the last returned dated ticket key. Traversal uses chronological dates, then the ticket's slug components in filesystem-independent byte order. Continue using the same scope and the returned cursor. The listing is live. A subsequent read reflects updates and insertions after the cursor, and a new traversal sees insertions before it. Removing the cursor's own record still permits continuation. Existing `repo://tickets` and `ticket_page` keep their whole-list digest and YAML output.

## Verification

- The official TypeScript MCP SDK replayed the same neutral fixtures against the Rust and Go stdio binaries. Ajv validated every page. The SDK observed the same records and opaque cursors, cross-root and cross-date refusal, invalid dates and query parameters, exclusion of a symlink target, byte-based clipping, wire progress order, cancellation and a succeeding request. Continuation after an inserted or deleted row was checked in both implementations. [SDK harness](verify-dated-ticket-pages.mjs)
- The native CLI checked successfully for Windows GNU and Linux GNU. The runtime parity and timing runs used macOS.
- Five warm MCP requests on this checkout returned 64 yearly records and 12,935 bytes. The Rust debug executable took median 11.9 ms for the first page and 11.8 ms for the first continuation. The Go executable took 4.1 ms and 4.5 ms. The December prefix returned eight records and 1,548 bytes in 4.8 ms Rust and 2.3 ms Go. The fixed Rust digest-verified first page measured 547.5 ms during the collection projection check. The dated pages and the fixed page serve different projections.
- The Rust goal, ticket, GraphQL executor, GraphQL filesystem context, and MCP suites passed 98 tests. The fixed-resource SDK regression passed on both binaries, including existing file/folder resource limits and path continuation.

The canonical repo build places the Go resource source under the authored repository and ticket domains. The Go layout regression verifies that this source is mapped into the server package once. The public installer run completed Go artifact production through that layout.
