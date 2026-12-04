# Ticket and Goal Collection Projection

GraphQL now applies slug filters before reading ticket documents and stops an exact partial-date lookup at the first valid match in chronological listing order. The executor shapes selected ticket fields and only the interaction values those fields need. Ticket file and author projections still see their recorded dependencies. Dated and undated lookups keep their original result order, and malformed or nonphysical documents remain outside the listing.

MCP retains the existing YAML shape and the full SHA-256 digest on `repo://tickets` and `ticket_page`. Continuations slice Unicode text in place and preserve the character offsets. A change to a later ticket invalidates a cursor even when it leaves page one unchanged. This guarantee requires scanning the whole collection for every digest-verified page. Goals keep their complete resource. Ticket and goal readers check cancellation between records.

## Measurements

Five samples per debug executable on macOS, through the official MCP SDK and the actual GraphQL command. The shared checkout contained approximately 3,600 ticket documents. The SDK reads were in one open session per executable. Values are median milliseconds.

| Request | Before | Updated |
| --- | ---: | ---: |
| `repo://goals` | 17.7 | 17.8 |
| `repo://tickets` first page | 622.6 | 547.5 |
| `ticket_page` first continuation | 643.4 | 557.6 |
| `repo://` | 560.4 | 474.4 |
| GraphQL unscoped exact ticket slug | 402.4 | 31.2 |
| GraphQL exact ticket collection filter | 431.3 | 51.5 |

## Verification

The SDK harness compared the baseline and updated executables against isolated ticket and goal documents. It checked the exact full YAML and its independently computed SHA-256, multibyte page boundaries, cursor offsets, a live invalidation on a later ticket, and the goal resource. The GraphQL cases checked historical ordering, dated lookup, filter results, nested aliases and recorded files. [SDK and GraphQL harness](verify-ticket-collections.mjs)

The five native suites passed 98 tests with the request cancellation checks included. A separate [dated ticket page](dated-ticket-pages.md) provides bounded summary records through MCP.
