# Direct Case Actions

The typed editor catalogue projects each specification design-case entry as a distinct cell and offers an Add case child only when the active case catalogue contains the exact entry id. The action uses the same insert edit and payload as the hosted case browser. Plain catalogue rendering stays read-only. The eight case-browser editors use this route. Lookup and seeding occur only as visible rows are rendered.

The regression covers the supported and unknown entry paths, existing browser, preview and action payload. Authored candidate IDs are filtered at runtime against the actual catalogue; a complete compiled per-catalogue inventory remains unverified because native compilation was blocked.

Verification: `repo cargo check` stopped before compilation because the installed repo required reinstall and the generated-source actor-typegen workspace dependency store timed out. A separate `repo tools exec rustfmt -- --check` was also blocked by the workspace dependency store.

## Stable row and hosted regression

The Add case action is now a child of the original trace row. The original key remains available when the row is folded, and its heading retains the clause and status. A bilingual Play regression expands DIN 4108 D-36, invokes its action and checks that the editor adds DINT-02 through the existing case state. The earlier edit truncated two editor files. Both recovered files match their saved baselines outside the single intended catalogue call in each, and rustfmt parsed both recovered files. The hosted test still requires a working Play origin.
