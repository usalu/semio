# Bounded Vite runtime for Layout release

The production Bun process in `20261227T052118751Z-58161-25unkp` transformed 2,539 modules. Warden cancelled it before bundle emission at 4,460 MB against the 3,276 MB Vite process cap.

The existing Vite artifact launcher supports an explicit Node runtime with `--experimental-transform-types` and `--max-old-space-size=2560`. The finite distribution command now accepts `--vite-runtime=node` only for releases, alongside the retained source-cut argument when supplied. The Layout ticket release phase selects it automatically. Vite still uses the native configuration loader and esbuild release minification. The original workspace continues to issue compiler capacity and own all staged artifacts. Live and retained routes keep their existing session selection and pinning.

Run the Layout release phase from the workspace. Its existing optional full source digest remains available.

```sh
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts' build-layout-react-release
```

The direct issued distribution command accepts the following selector.

```sh
repo '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts' build layout react release --vite-runtime=node
```

Vite's actual native configuration loader evaluated the real Layout release configuration on Node v24.22.3 with the launcher flags in `20261227T052529933Z-78768-6kueeg`. It returned 33 plugins, including React, Tailwind and the production browser artifact plugin, and the ESM worker format. Node emitted existing type-stripping and typeless-package warnings. The runtime selection fixture reproduced the missing option in `20261227T052438557Z-74837-gyyiec`. Five focused tests passed after implementation in `20261227T052503762Z-76584-2d626c`, with Ajv checking the language-neutral runtime contract.

These checks did not execute a full bundle. Its peak RSS and completion under Warden remain to be verified by the release run.
