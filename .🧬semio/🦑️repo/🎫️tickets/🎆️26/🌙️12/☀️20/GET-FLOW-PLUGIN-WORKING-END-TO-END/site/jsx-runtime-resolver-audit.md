# Captured JSX runtime resolver

The closure Bun loader redirect skips relative specifiers, while its semio-source namespace resolver checks the requested name directly against captured images without consulting the importing module resolution map. An extensionless JSX runtime specifier mapped to a .js image can miss it. This is a source-supported diagnosis, not an independent reproduction. Test the real loader with an extensionless relative JSX runtime and an undeclared sibling refusal; keep resolution restricted to authenticated declared mappings. No runtime source was changed or build started.

## Reproduction and correction

A language-neutral fixture declares `./dialect/jsx-runtime` on its exact TSX importer and binds it to a captured `dialect/jsx-runtime.js`. The real closure scanner detects the implicit runtime. Bun's native module loader produces the expected object, while the captured loader reproduced the missing module (run `20261227T052050839Z-15760-xmgpuc`).

The loader now redirects relative, non-installed source specifiers through the existing authenticated per-importer resolution map, just as it already does for captured bare imports. Internal captured-reader specifiers retain their existing reserved redirects; installed resolution remains unchanged. The captured image gate still checks the mapped target. There is no filesystem or alias fallback. Tests exercise a captured but undeclared sibling and a runtime declared only on the wrong importer, both refused. The JSX classifier and transpilation options were left alone.

The focused real-loader suite passes all six tests and 45 assertions, including comparison with the native Bun oracle (run `20261227T052810768Z-38845-2igg6q`). A combined run also passed the pure resolution test, but its three child-invocation cases and teardown could not run under `repo tools exec --light` because that route does not supply the original Script process invocation (run `20261227T052755715Z-38054-od1pw6`). No production build or promotion was launched.
