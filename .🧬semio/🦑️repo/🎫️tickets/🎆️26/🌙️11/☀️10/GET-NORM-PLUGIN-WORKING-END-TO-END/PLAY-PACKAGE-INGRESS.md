# Play Package Ingress

Play declares `@semio-tech/s-dev-catalog-ts` as a workspace dev dependency and the catalog exports `./generated/plugins`. Before setup, neither the Play nor the semio-tech owner directory had a dependency projection, so imports from Play failed.

The repository-managed scoped route `repo dependencies sync --scope 🏢️semio-tech` adopted an existing fleet generation and published owner and Play bindings; Bun then resolved the catalog export from the Play directory. The sync completed ownership and preservation verification successfully (exit 0; run `20261213T164653941Z-97051-o90vgn`) and collected three superseded dependency generations. No manual links or unrelated-root installs were performed.

Validation: the previously failing `repo tools exec --light bun -- test ./🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/📦️publication/🧪️tests/🟦️.ts` passed 6 tests and 43 assertions. The Play page Vitest suite also passed 19 tests using its stock config and source registration.
