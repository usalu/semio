# Site promotion receipt and erasable constructors

The declared destination receipt condition was missing from promotion parsing and execution. Promotion now validates the condition and, under the existing publication lock after recovery, compares the raw receipt hash or absence before planning. Dry runs reject interrupted publication and stale conditions without writing. The schema and existing independent Ajv fixtures define the condition.

The native adoption refusal and Cargo slot timeout now use erasable TypeScript fields with identical constructor semantics. The slot deadline regression checks the timeout details.

Verification: receipt CAS suite 2 passed (25 assertions); selected existing site promotion suite 6 passed; native adoption suite 7 passed (62 assertions); slot deadline suite 3 passed (8 assertions). The OS TypeScript root checker checked the site command, publication, receipt suite, adoption and slot lock with zero errors; this is not a full dependency-closure check.

Files:

- [🟦️.ts — 📤️publication](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts)
- [🔬️receipt-cas.test.ts — 🧪️tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/🔬️receipt-cas.test.ts)
- [🔬️receipt-cas.json — 🧪️tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/🔬️receipt-cas.json)
- [🟦️.ts — 🛬️adoption](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🛬️adoption/🟦️.ts)
- [🟦️.ts — 🔒️lock](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔒️lock/🟦️.ts)
- [🟦️.ts — ⌛️slot-deadline](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/⌛️slot-deadline/🟦️.ts)
