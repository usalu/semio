# Static-site and activation diagnostics

Removed an undeclared stored-component bypass absent from the activation component contract, leaving the normal prepared, receipt and freshness checks. Replaced TypeScript parameter properties with erasable field assignments, used an empty forbidden-word list when absent, rejected a pinned selection when its argument list is absent, and narrowed the already validated staged-file bytes before writing.

Strict `tsc --erasableSyntaxOnly` passes for the static routes closure. Four focused recovery, route and streaming tests pass. The overlong lock path is rejected before staging with a typed `invalid` process lease refusal; its test now checks the stable error code and key and confirms the published target is untouched. The combined activation/site suite passes all 30 tests (301 assertions). The OS-configured TypeScript root check reports zero diagnostics in the four changed production sources; it checks those roots rather than their entire dependency closure.

## Files

- [🏭️runtime/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔌️vite-plugins/🚀️activation-vite-plugin/🏭️runtime/🟦️.ts)
- [🛰️routes/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts)
- [🌐️static-site/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts)
- [🏗️producer/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts)

- [Static-site publication tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/🟦️.ts)
