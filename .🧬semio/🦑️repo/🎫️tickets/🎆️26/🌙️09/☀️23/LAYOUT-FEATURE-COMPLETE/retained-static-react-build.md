# Retained static Layout React build

The live React release linker recorded more than 40 missing imports and exports after concurrent framework changes. The diagnostic linker reported 2,024 modules and zero problems for retained cut `c44e416b9086ad41321dcd40d556faaac7eca72fa8df77882709d9fde3fa68c9` when it resolved workspace packages into that cut. A raw checkout snapshot points its JavaScript package links through the live dependency store, so its root alone cannot establish source consistency.

The browser entry and the Vite config have different source closures. The retained cut's `🏗️builder/🌐️vite/🟦️.ts` imports `📦️release.ts`, which is absent from both its directory and its immutable source rows. The live checkout contains the file. The two other locally retained cuts, `0f41a26f0644` and `2c55b073aa0c`, also lack it. A releasable retained cut must capture both closures.

`distribution build <variant> react release --source-cut=<digest>` now holds the exact retained cut through the repository preparation overlay. The overlay binds scoped workspace packages to captured sources. The original workspace continues to issue and own Vite storage, published engine inputs and artifact output. Vite resolves the entry and configuration inside the overlay and includes the resolved config path and bytes in compiler state identity. The child receives the existing snapshot environment, which routes shared products and dependency paths to the Original. The Original's published playground session is checked and held while selecting the contribution and packaging the guests.

Run through the ticket's release Original wrapper from the repository root.

```sh
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts' build-layout-react-release --source-cut=c44e416b9086ad41321dcd40d556faaac7eca72fa8df77882709d9fde3fa68c9
```

The source-cut selection fixture failed before the route was implemented in run `20261227T042449777Z-18718-19n6j2`. After implementation, four tests passed across the retained and ordinary distribution suites in `20261227T042827195Z-35386-owjcs4`. SQLite independently checks the accepted argument vectors. The TypeScript parser checks that the compiler receives overlay source paths, Original cache and catalog paths, and the snapshot child environment. The overlay and published session modules loaded through their real entry points in `20261227T042836534Z-36574-ifv81a`. Full distribution packaging is tracked by the POC release run.

## Session lease order

The retained build reached Vite in `20261227T045812023Z-94279-rj7s14` and refused compiler capacity because the Original's published session read was already held. The retained build and named local-site build now read and validate the session for planning, capture the SHA-256 of each exact source file, and release the initial reader. Vite first acquires compiler capacity, then reopens the session alongside its declared artifacts. The artifact group validates the complete session roster and file digests and keeps the published session leased through the compiler and final inspection.

The focused route test reproduced the missing input pin in `20261227T050406643Z-28388-vib9w5`. Four retained and ordinary selection tests passed in `20261227T050550937Z-52098-l4t3os`. The real lease-only regression acquired counted compiler capacity, reopened the managed Layout session and independently checked all three source hashes in `20261227T050712197Z-58454-8pznqc`. The same path refused a changed catalog hash before invoking the compiler callback in `20261227T050724533Z-59700-dw0531`.

```sh
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/verify-layout-session-input.ts' verify
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/verify-layout-session-input.ts' verify --changed
```

The changed-pin command should exit with code 1. Neither probe launches Vite or publishes a package.
