# Staffage framework typecheck, 26 December

The site-specific TypeScript program passes: repo tools exec --light tsc -- --noEmit -p 🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/tsconfig.site.json; run 20261226T143429542Z-33441-mby9t6, exit 0.

The root site tsconfig includes builder sources and tests that the narrower site config excludes. Its full check remains failing: run 20261226T143454191Z-34316-m1vrp4, exit 2. First failures concern optional disk reservation timestamps, a missing process footprint property, native build admission event fields and component pass result types; later diagnostics concern other repository modules. The React ref errors were resolved by canonical type resolution.

The React issue was caused by identical 19.3.0 type packages in separate physical cache lanes. The inherited site config now resolves React and JSX declarations through root node_modules, with root type roots; no cache or lockfile changes were made.

Process repairs align the host capacity TypeScript declarations with existing schema fields and messages; use erasable class fields; restore typed lease and Linux observation ports; narrow progress unions; and explicitly check the native mount identity before use. The identity guard preserves the existing requirement that a mount observation must succeed.

Modified source files:
- 🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/tsconfig.json
- 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🩹️repair/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🔒️leases/📈️standing/🤝️yield/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🐧️linux/🟦️.ts
- 🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts

The managed repo test request timed out after 300 seconds without a verdict (blocker g1-m03-404). The registered Bun runner was then invoked through repo tools exec --light bun -- test with the idle-grant and admission tempfail test files. Run 20261226T143705203Z-39053-60etnx passed: 20 tests, 178 assertions, zero failures. The idle-grant suite checks the language-agnostic cases against the independent Python oracle.
