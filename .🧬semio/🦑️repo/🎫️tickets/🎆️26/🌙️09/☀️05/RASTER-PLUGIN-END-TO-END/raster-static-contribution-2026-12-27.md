# Raster static site contribution

At 07:18 UTC on December 27 the normal production distribution command resolved Raster's Vite configuration and browser entry, but Raster's contribution lacked its owned site declaration. The command projects `SEMIO_STATIC_SITE` through `distributionStaticSiteV1(site)` instead of inheriting the caller's flag. The Vite release configuration uses that projection to select the static route layout and copy only compatible staged runtime assets. The omission also made Raster ineligible for the framework's site publication command.

Raster now declares a single bilingual editor, local browser storage, Surface/Editor/Graph and a 300,000,000-byte site budget in its owned site configuration. The budget matches the existing single-editor site convention. An owned SVG provides the required site artwork. The production contribution loads all three files through its real workspace ownership boundary. These are browser configuration files, so the ongoing native compiler capture `dc90662909fd` can continue; regenerate the plugin catalog using the live contribution once that compiler produces the Raster browser module.

The neutral fixture originally failed because the contribution returned no site (`20261227T072021959Z-71160-fsuri0`). The fixed declaration passed the canonical production projection, both the repository validator and Ajv, and independent Sharp SVG decoding (1 test, 13 assertions, `20261227T072058737Z-73278-8p8gq0`). Vite output and browser behavior still require the mounted candidate.

The selected Vite configuration imports the ordinary release playground session from `.cache/b/p/m/browser/release/sessions/raster/🎮️playground-session/🟦️.ts` before bundling. That session was absent during preflight. After catalog generation, stage the Raster-only session with the registry's owned `session raster` command, then run the ordinary distribution build. The session compiles the already-generated catalog projection, publishes its own receipt, and does not compile another native component.

```sh
SEMIO_LAND_CACHE=/Users/ueli/.l/raster SEMIO_RASTER_SITE_TASK_MEGABYTES=768 SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release S_DATA_DIR=/semio SITE_PLUGIN_CATALOG="$PWD/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" repo './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/launch.ts' "$PWD" '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📜️script.ts' session raster
```

All eleven other artifact requests emitted by the production configuration for Surface/Editor/Graph are present with repository receipts (`20261227T072130659Z-74865-9ldonl`). These cover the three engines, Infinite fonts and seven Canvas packages. The Raster browser module and session are separate prerequisites.
