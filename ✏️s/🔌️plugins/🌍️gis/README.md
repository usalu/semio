---
name: gis
kind: user
---

# gis

The GIS plugin: maps and terrain.

## Artifacts

| Artifact | Kind | Content |
| --- | --- | --- |
| `🗿️artifacts/🗺️gismap` | `s.gis.gismap` | 2D tiled map |
| `🗿️artifacts/🏔️gisterrain` | `s.gis.gisterrain` | 3D terrain |

## Layout

- `🗿️artifacts/<artifact>/🏅️standards/🔖️1/🪆️subsets/✳️any/`: `🧬️schema`, `✏️editor`, `👁️viewer`, `🚪️io`, `📚️examples`, `🖼️assets`, `🔮️oracles`, `🧪️tests`
- `🗿️artifacts/<artifact>/📦️packages/`: Rust and TypeScript packages
- `📦️packages/🟦️typescript`: TypeScript package of the plugin
- `🧪️tests`, `🔮️oracles`: tests and oracle registration of the plugin
- `🏭️bridge`: native bridge

The hub composition lives in `🌎️hub/🧩️compositions/🌍️gis`, the dev variant in `✏️s/🧑‍💻dev/🎭️variants/🌍️gis`.

## Dev

Run from the repository root.

| Playground | Command | React port | WGPU port |
| --- | --- | --- | --- |
| Map | `repo ./📜️script.ts dev playground gis2d react prototype` | 6040 | 6140 |
| Terrain | `repo ./📜️script.ts dev playground gis3d react prototype` | 6083 | 6183 |

## Tests

```sh
repo run @semio-tech/gis-js:test
repo run @semio-tech/gis-plugin:test
repo run @semio-tech/gis-gismap-rs:test
repo run @semio-tech/gis-gisterrain-rs:test
repo test-file <path to a test file>
```

The first runs the TypeScript suites of the plugin, the second the hub composition laws (TypeScript and Cargo), the next two the artifact crates.
