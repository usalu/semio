# CAD release browser site and private Pages packing

30 December 2026, 16:31 UTC. Read-only inspection used the registered command help, current owned command sources, and the managed products path. No build, pack, publication, or browser run was started.

## Registered native release build

```sh
repo dev browser-site cad release --component-source=631bba2bbd27cd62b1de95baa17b78785e3ef375c4a44ff8ada8b055012cdfb9
```

This command can replace the prototype wrapper's renderer compilation. It validates the exact live release invocation, opens the managed component cut, compares frozen and live component declarations, runs the descriptor producer, holds the cut while constructing a local-only catalog and session, and consumes component and renderer support under validated generation leases. Its React build forces both site and isolated-session modes. The explicit component cut covers component sources and dependencies. The Vite configuration and browser source are resolved from the live checkout in the distribution script.

A successful command prints `Local site cad: <path>`. The durable output owner is `os-dev:local-site:cad:react`, and the default this-machine path is `/Users/ueli/Documents/semio/.cache/b/p/m/vite/release/50ff74a22a63807c/out`. Use the printed path as the source of truth if the products root differs. The compiler stages in a temporary directory, validates the held inputs, and publishes output plus its ownership inventory. The temporary directory and active leases close after the command. No directory existed at the derived path at 16:30 UTC.

## Private Pages packaging

Create a fresh private destination with a `.git` marker directory and a `CNAME` file containing `cad.semio-tech.com`. This is the same target admission as the existing candidate wrapper. Keep the public Pages checkout separate.

```sh
repo '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts' static-site cad "$CAD_RAW" "$CAD_PRIVATE"
```

The CAD site declaration explicitly accepts both raw and gzip component cores. The CLI checks the required file roster and writes the versioned preview and receipt. It takes a directory path and currently omits `sourceArtifactOwner` on the lower-level packer. That option is already implemented, including inventory and content rechecks. The generic `repo dev browser-pack` command reads the regular `os-dev:cad:react` owner, so it cannot consume the isolated-site output. Its explicit raw export only admits BIM. A managed local-site Pages path would need to select the `os-dev:local-site:cad:react` owner under a held reader or invoke the owned pack-input seam; the current CAD CLI can consume the fresh physical output path directly. Do not feed owned output to the prototype `native-input` overlay, which mutates its input, recopies modules, and overwrites component receipts.

## Qualification gap

The release distribution gzip-encodes each component core and rewrites the module binding, producing a `*.core.wasm.gz.bin` route. The Pages packer preserves this representation: encoded split files have octet-stream type and identity encoding; smaller startup cores may remain as one file. Extension cores are on demand and split. The existing required `verify-cad-native-site.py` verification assumes the old prototype raw-core route and WebAssembly manifest type. It would reject a native release output even if the packaged bytes are correct. Verify the raw and gzip representations, check original WASM bytes after decompression, and compare them against the exact materialized/transpile evidence. Keep release and file receipt checks in place. The command above does not by itself establish the remaining content checks or qualify the candidate.

References in the workspace are the registered `browser-site/🟦️.ts` (21–43), `distribution/📜️script.ts` (106–143), `distribution/🔌️components/🟦️.ts` (71–78), `static-site/📦️pack/🟦️.ts` (117–172), and the [existing CAD verifier](production/verify-cad-native-site.py).
