# Distribution engine roster parity

Production Vite and distribution artifact inputs retain Graph even when the authored engine roster omits it; only `omitUndeclaredGraph: true` explicitly permits its omission in Vite. `SEMIO_SITE_PREVIEW` alone does not grant that opt-in. The graph prerequisite selector previously filtered all declared omissions, causing Lowpoly to request the Graph artifact without building its producer. It now uses the same omission policy as Vite and artifact inputs, so production Graph is retained. The neutral production fixtures, independent SQLite expectations, and Vite source-call assertion now match that contract.

The distribution, omission, and engine facet focused suites pass 25 tests (167 assertions). Explicit Vite-only preview opt-ins may still stage the Graph artifact conservatively because that option is not a planning declaration; no production Graph was removed. Energy site files and the running native release were not changed.
