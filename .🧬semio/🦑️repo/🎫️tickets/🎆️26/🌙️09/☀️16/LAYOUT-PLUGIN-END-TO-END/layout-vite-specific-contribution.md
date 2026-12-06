# Layout Vite Specific Contribution

The managed live React run activated and staged Layout but passed the framework fallback Vite configuration. Its default inventory and browser entry are intentionally empty, so resolving `layout` failed. The authoritative Hub Layout component playground declaration had no `devContribution`; the generated catalog faithfully omitted it.

The Layout playground now declares its Specific-owned contribution. Its schema selects a Specific inventory Vite config and a Layout entry that boots the selected variant with the Specific catalog. This keeps identity resolution and owner-bound path validation intact. Generate the catalog with `repo run @semio-tech/s-dev-composition:generate`; a complete product run was not repeated here.

The neutral route fixture first failed because the contribution was absent. The focused managed 256 MB test then passed, comparing the manifest against independent smol-toml and validating the contribution schema with Ajv, as well as checking entry/config structure and path limits. A separate managed Bun invocation imported the actual Layout Vite config successfully.

Files: `🌎️hub/🧩️compositions/📏️layout/🧩️component/📦️packages/🦀️rust/Cargo.toml`; `✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json`; `✏️s/🧑‍💻dev/🎭️variants/📏️layout/🏗️builder/🌐️vite/🟦️.ts`; `✏️s/🧑‍💻dev/🎭️variants/📏️layout/🚀️entry/🟦️.ts`; `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/📏️layout-route/🧫️fixtures/🔣️.json`; `✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/📏️layout-route/🟦️.test.ts`.
