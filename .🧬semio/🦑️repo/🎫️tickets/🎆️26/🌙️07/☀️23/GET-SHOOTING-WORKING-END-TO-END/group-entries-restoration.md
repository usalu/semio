# Plugin group registry projection

The live plugin lifecycle imported a missing sibling module. The restored projection merges catalog and retained entries by plugin identity, overlays locally loaded manifest tags and dependencies and their registered module URLs, and excludes hub document programs. Availability lookup checks the exact identity and observes cancellation before and after the asynchronous source listing; a source failure is propagated so it cannot authorize retention.

The language-neutral JSON fixture covers precedence and live dependency projection. The focused Bun test also checks hub exclusion, lookup and cancellation, and validates returned entry shape using Ajv. Run `20261226T210439723Z-9946-q8i4t9` failed on the missing module before implementation; `20261226T210455874Z-10907-m26x8s` passed both tests. Read-only import run `20261226T210528376Z-12610-yl1ces` resolved both requested exports. No full build or browser run was started.
