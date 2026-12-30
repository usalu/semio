# IFC editor R248 release evidence

R248 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,587,414 bytes with inventory `52e678f5c196a145d94b12634d5e79ea6792667828ce28d62c3a8b016474f084`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

Keyboard focus remains on available page buttons as an entity search or spatial listing advances. At a first or last page, the entity search hands focus to its result selector and the spatial browser hands focus to the current hierarchy heading. Paging preserves the selected product and source bytes.

A generated IFC4.3 fixture with 513 searchable groups and 129 storeys verified both directions and both page boundaries in Chromium. Stock Firefox verified the same focus outcomes with programmatic activation. Both browsers exported the original source bytes. Independent WebIFC verified the groups, storeys, owning project and existing wall. The separate large-search test now checks the synchronous GlobalId index and uses a text query to exercise asynchronous cancellation.

| Verification | Run |
| --- | --- |
| Exact R247 reproduced focus on a disabled search page button | `20261229T210811583Z-79725-2lcgal` |
| Exact Chromium search, hierarchy and property paging, 7 tests and 81 assertions | `20261229T211027005Z-84742-p3a3zv` |
| Stock Firefox 162.0.1 and independent WebIFC | `20261229T211130055Z-87423-buo0yr`, `20261229T211015201Z-84315-cluiyd` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T211112652Z-86781-xx03ye`, `20261229T211130039Z-87426-pw9rub`, `20261229T211129957Z-87424-jz53ed`, `20261229T211141124Z-87870-zthqv3` |
| Pages stage and independent installed byte match | `20261229T211147474Z-88097-92f5a9`, `20261229T211151230Z-88241-hrzcao` |

[R247 property focus evidence](ifc-r247-release.md) · [Production gates](ifc-production-gates.md)
