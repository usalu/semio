# Group editing conformance

The existing language-neutral corpus covers grouping, ungrouping, renaming, replacing group lists, joining loose frames and deleting grouped frames. The Layout model is compiled from its authored Rust source into the focused runner. SQLite independently resolves the group graph, parent membership and cycle checks.

All 31 corpus cases passed in `20261228T104120174Z-73187-z7i9jl`. The two implementations agreed on 14 accepted operations and 17 diagnostic refusals. The Rust runner also checked that the quoted allocation matched the built group rows on each accepted case.

The same corpus then passed all 31 TypeScript mutation decisions and all 14 inverses in `20261228T104521204Z-80892-1xotz9`. This runner invokes the authored TypeScript evaluation, diff application and inverse paths directly. The registered native mutation and mounted browser suites are still pending.
