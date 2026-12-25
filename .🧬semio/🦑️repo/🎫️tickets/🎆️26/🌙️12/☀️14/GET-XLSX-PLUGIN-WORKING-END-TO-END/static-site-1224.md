# Static site of a playground variant for GitHub Pages (2026-12-24)

Stage: `/Users/ueli/.l/3f08/xlsx-work/stages/site` (work copy `/Users/ueli/.l/3f08/xlsx-site`). Scripts, logs and output: `/Users/ueli/.l/3f08/xlsx-work/site`.

## Command

Release, once the component and engines can be built:

    repo run @semio-tech/framework-os-dev:build-<variant>-react-release -- github-pages <site-folder>

(`build-<variant>-react-release` is inferred from the variant catalog; it runs `🚚️distribution/📜️script.ts build <variant> react release`.) An existing deliverable is republished with `📜️script.ts site <deliverable> <site-folder> github-pages`.

Inputs: variant (`stdio-xlsx`, later `lowpoly`); component modules published and receipted under `.cache/b/p/m/browser/<profile>/modules`; engines under `.cache/b/p/m/browser/<profile>/wasm-packages`; fonts; `SEMIO_PLUGIN_CATALOG` with a catalog that has the variant row and its `devContribution`. Profile `prototype` or `release`. Output: the repository artifact store, then the site folder.

## Gaps found by reading

- The committed descriptors are stale, so the generated catalog is nearly empty; the proof uses the rows captured by `lib6.sh`.
- The distribution build declares all four engines (surface, editor, graph, puzzle) as inputs. Puzzle is not staged anywhere, so `repo run` cannot pass without building it. The proof runs the same `vite build` directly, with the three staged engines.
- No release component and no release engines exist.
- Nothing checked file sizes before. The repository already had gzip component cores (`gzipComponentCores`, decoded by the shard worker); the OS distribution build did not use it.
