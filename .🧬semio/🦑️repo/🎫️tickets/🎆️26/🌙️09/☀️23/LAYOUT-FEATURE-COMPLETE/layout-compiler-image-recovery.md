# Layout compiler image recovery

The native release run `20261227T024930785Z-93449-ixj27x` captured source digest `c44e416b9086ad41321dcd40d556faaac7eca72fa8df77882709d9fde3fa68c9` at `/Users/ueli/.l/3f08/c/c44e416b9086`. The current warm run directory is `wzuS4WE`; compiler outputs and unit records also use the shared compiler lane. At 05:37:16 UTC the process was still running, with 1,121 units logged and 2,419 MiB free in the mounted child. The run had reused 205 local and 24 fleet units. These observations are from `20261227T053716579Z-39376-6bzkw0`.

## Retry preserving the current compiler image

If the running release fails with an image-capacity error, let its owner finish and release the image and lane leases. Retry the same physical checkout through the release owner.

```sh
SEMIO_COMPILER_CHILD_REBIRTH= SEMIO_LAYOUT_RELEASE_SNAPSHOT=/Users/ueli/.l/3f08/c/c44e416b9086 repo tools exec --light --language=en bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/stage-layout-catalog.ts' publish-layout-release-component
```

The phase maps the snapshot variable to the first-party `components describe layout --profile release --facet browser --snapshot-root` request. The empty rebirth value selects the existing image. The warm driver can reuse completed units whose source frame, toolchain, profile and dependency facts still match. Age and headroom admission still apply. The retry can refuse again if the owner cannot reclaim enough eligible space. The restart guard and compiler-admission thresholds remain in force.

The exact unit-lane plan below is read-only. It returned `held` for `p91c8e8` in `20261227T053708927Z-38841-k5k5ls`. The warm run identifier is a distinct resource. An eventual eligible status is an owner-cleanup decision, not a requirement to remove reusable Layout units.

```sh
repo tools exec --light --language=en bun -- '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts' --semio-unit-cache plan --root /Users/ueli/.l/3f08/x/p-16c1dec9/m/u --lane p91c8e8
```

## Managed rebirth when the funded quote grows

The current parent receipt authorizes 17,178,820,608 filesystem bytes. The committed child and the current first-party quote both report **17,072,914,432 filesystem bytes**, read in `20261227T053529064Z-30446-tfrtps`. Waiting rebirth currently returns `fit` and cannot add capacity. The 16,282 MiB figure is the mounted usable filesystem measurement, not a smaller pinned receipt.

When a later approved funding change produces a strictly larger quote, the separate owner command is:

```sh
SEMIO_COMPILER_CHILD_REBIRTH=waiting repo tools setup toolchains rust
```

The prior release used this owner path. It queues for exclusive child custody for up to 300 seconds, checks the host floor and the allowlisted rebuildable content, and retires the old image before creating the new funded one. It leaves the pinned checkout outside the child in place and discards local compiler units, lanes, and published binaries inside the retired child. Reuse after actual rebirth depends on independently retained or fleet units. Current source evidence establishes no first-party command that grows this image while preserving its in-image warm data. The `--minimum-lane-free` option changes admission only.

This audit queried the active run and storage policy. It started no build, resize, collection, or cancellation.
