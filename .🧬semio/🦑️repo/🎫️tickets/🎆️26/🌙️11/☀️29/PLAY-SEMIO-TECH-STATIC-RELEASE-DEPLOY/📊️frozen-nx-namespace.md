# 🧭 Frozen Nx Namespace Startup

The generated Nx \`cache-directory.js\` patch compared its cache path to the watched workspace's \`.cache/b/r/m/nx/artifacts\`. Frozen runs set the watched workspace to the snapshot but bind \`SEMIO_NX_FIXED_STORAGE\` and \`NX_CACHE_DIRECTORY\` to the live machine-state partition. The two paths therefore differed before Nx could enter the authorized cache operation.

The authored Nx patch now applies the machine-state mapping, including the 120-character absolute-path rule and the private workspace-within-state exception, before checking both exact bounded paths. The original authority and namespace checks remain. No generated Nx files were changed; the toolkit must be reprovisioned from the modified patch.

A language-neutral fixture drives a focused patch-level regression against the repository's \`machinePathV1\` implementation. Before the change the frozen workspace case failed; afterward all eight cases passed, including ordinary roots, private roots, invalid and overlong declarations, sibling-prefix handling, and forged fixed/cache paths. Command: \`repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🩹️patches/🧪️tests/💽️namespace/🟦️.ts'\`. The changed patch hunk's old/new line counts were also checked. The actual release was not rerun here.
