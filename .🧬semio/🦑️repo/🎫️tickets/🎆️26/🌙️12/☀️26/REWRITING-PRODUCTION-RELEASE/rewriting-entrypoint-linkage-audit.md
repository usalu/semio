# Rewriting entrypoint linkage audit

The bounded audit found no additional direct missing runtime export in the Rewriting entry's immediate providers. No production source was changed or build run.

- `✏️s/🧑‍💻dev/🎭️variants/♻️rewriting/🚀️entry/🟦️.ts` imports the format catalog, specific OS catalog, framework boot, and document-exit lifetime handler. Direct Bun imports of their actual source/package export files resolved the named bindings: format catalog in run `20261228T171513840Z-77208-9j0guj`, and the remaining three in `20261228T171531773Z-78429-guxa4j`. The former run subsequently failed on a bare package import from a workspace-root eval; that eval's module resolution context is not the Vite entry's and does not establish a release defect.
- The actual Rewriting Vite configuration imported and exposed its default function in `20261228T171541255Z-78978-a2ira7`. This is a module linkage check, not a build.
- The authored Rewriting tests passed, 2 tests, run `20261228T171639470Z-82486-7j8743`. They check the bilingual site contribution and root selection.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🟦️.ts` dynamically imports `virtual:semio-active-renderer` during browser boot. Source-module imports do not execute or validate that Vite virtual boundary, mounted UI, runtime browser dependencies, or the release candidate. The renderer and UI named scans are separately covered; actual candidate browser execution remains necessary.
