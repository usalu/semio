# Retained Layout host candidate

The ticket runner holds the original release session, the Vite artifact owned by `os-dev:layout:react`, and the managed Layout guest under repository readers. It verifies the retained Vite marker and every declared host file against the prior site receipt or the retained raw shell digest. It stages the declared guest through the normal browser artifact copier, including Preview 2 import rewriting and streamed core compression. It rebuilds the Vite artifact marker from actual staged output. Previously published package assets absent from that marker are copied from the baseline after their published digests are confirmed. The private site publisher reuses production planning, validation, packing, and rendering.

The publisher uses a short work name for a fresh private destination. The longest existing font route is 130 UTF-16 units. The previous staging format would reach 259 units from this ticket and the shortest ordinary installation journal inside the ticket would reach 257. The candidate final paths fit the 256-unit limit. The regular site publisher and promotion retain their transactional installation behavior for the Pages checkout.

Run a baseline replay from the workspace.

```sh
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/retained-layout-site.ts' candidate --verify-baseline
```

For a new guest, publish the native Layout browser artifact through its managed release owner first. Compute the SHA-256 of that owner's `🧾️receipt.json` after publication. Pass that exact digest to the runner.

```sh
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/retained-layout-site.ts' candidate --guest-receipt=<sha256>
```

Both guest modes need the prior Layout checkout at `../layout.semio-tech.com` and use the retained Vite artifact by default. The artifact has marker digest `1b0149dd6981cd0c8a2148e1bcd22b6a26b8d9a0eac691684df6876576320dc4`. Both modes hold the managed release session and guest. The runner requires the requested guest receipt. It refuses to attest the baseline guest as a new one. It verifies the staged guest's component receipt, source receipt, transpilation receipt, and uncompressed cores. Each successful run retains a `candidate.json` beside its site under the ticket's generated directory.

## Recover the host from the installed site

Use `--host-source=installed` if a fresh React build replaces the old Vite owner. The runner verifies the pinned receipt of `../layout.semio-tech.com` and the installed copy of the exact 199-file Vite marker. For each file in that marker it takes the host runtime bytes from the installed checkout and verifies the staged copy against its recorded SHA-256 and length. It takes the three Vite-generated shells from `🗑️generated/retained-layout-shell.html` under the raw-shell digest pinned in `retained-layout-inputs.json`. It stages the guest from the managed browser artifact reader through the same component copier. The installed-host route records its source in `candidate.json`.

```sh
repo tools exec --light --language=en bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/retained-layout-site.ts' candidate --verify-baseline --host-source=installed
repo tools exec --light --language=en bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/retained-layout-site.ts' candidate --guest-receipt=<sha256> --host-source=installed
```

The alternative baseline replay wrote `🗑️generated/l-APL9IB/site` in run `20261227T064516878Z-29602-ttl5ri`. It produced the same receipt `58328baf4c2844a23f4ff6becc98642b7ff60cb729f8099363ebae686a57cca9` as the Vite-host replay at `🗑️generated/l-tAQfKU/site`. The two candidates also agree on the managed guest receipts and core digests. Python independently checked the actual size and SHA-256 of every one of the 217 files in both candidates in `20261227T064547682Z-31132-5otd33`. The retained Vite owner and installed checkout were untouched.

This fallback is available while the pinned installed checkout and raw shell remain available. Try a fresh React build as a private candidate before replacing that checkout.

## Verified baseline replay

Run `20261227T044513710Z-27303-5kxwuj` wrote `🗑️generated/l-Us7tDm/site`. The site receipt is `58328baf4c2844a23f4ff6becc98642b7ff60cb729f8099363ebae686a57cca9`. Python independently validated all 217 published file digests and sizes in `20261227T044539759Z-29730-h6f0ff`. Of those files, 212 match the prior site byte for byte. All three repacked guest cores decode to the same previous WASM. The two generated pages carry the current publisher's startup and browser support markup while referencing the same host bundle. The Site publication and promotion suite passed 41 tests in `20261227T044524043Z-28479-t7inbe`.

```sh
repo tools exec --light --language=en node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/pages-smoke.mjs' '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/🗑️generated/l-Us7tDm/site' chromium --candidate
```

The existing smoke runner used a transient host and checked the demo in Chromium without cross-origin isolation. There were no browser, console, or HTTP errors and no horizontal overflow in `20261227T044610033Z-33086-m52tj1`.

| View | Boot | Canvas | Requests | Encoded response bytes |
| --- | ---: | ---: | ---: | ---: |
| English desktop | 2,666 ms | 792 × 918 | 57 | 4,357,520 |
| German mobile | 2,487 ms | 390 × 756 | 55 | 4,343,581 |

A fresh guest candidate still runs the retained React host, including its embedded session and tool surface. Browser behavior tied to later frontend changes requires the fresh host. This baseline candidate has not exercised the new guest, export paths, or PDF and SVG output. The candidate was kept private and neither the earlier Vite artifact nor the Pages checkout was written.

## Transactional promotion

Promotion verifies the exact candidate receipt and checks HTML references in-place. The existing destination transaction stages only the files it will write. Each staged candidate file is fingerprinted again against the pinned receipt before installation. This removes the redundant long-path copy beside the candidate while keeping the destination lock, journal, recovery, release retention, and protection for user-owned files.

The deep path fixture failed on the previous staging copy in `20261227T044800053Z-42811-hx21n8`. The updated Site suite passed 42 tests in `20261227T044832283Z-46074-dvvd9r`, including actual installation to a synthetic destination that preserved its existing CNAME and received the exact candidate receipt and files.

```sh
repo tools exec --light --language=en bun -- '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts' promote --candidate '<verified-site>' --receipt-sha256 '<pinned-manifest-sha256>' --destination ../layout.semio-tech.com --dry-run
```

The read-only plan from the retained baseline candidate to the real checkout passed in `20261227T044832219Z-46073-0a89po`. It planned five writes, zero removals and 212 unchanged files. The command accepts either verified candidate. An authorized actual promotion uses the same candidate and pin with `--dry-run` omitted. No promotion wrote to the real checkout in this task.

## Candidate from a finished Vite build

The Site command can package a complete authored Vite build directly with the corresponding first-party contribution. It preserves the build's guest and reads its publication assets from the workspace. Use a short, unused direct child of the ticket's generated directory so the staging and final paths fit the portable bound.

```sh
repo tools exec --light --language=en bun -- '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts' candidate --build '<finished-vite-out>' --contribution '✏️s/🧑‍💻dev/🎭️variants/📏️layout/🧬️schema/🔣️.json' --variants layout --destination '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/🗑️generated/c-next'
```

The command prints the candidate path and `receiptSha256`. Use that path with the Chromium smoke script and both values with `promote`. The direct CLI was exercised with the known retained Vite artifact as input, without repackaging its managed guest. It created 217 files at `🗑️generated/c-fresh` in `20261227T045007626Z-55348-poamq2`, with receipt `346115f2ddcd1a67e8ce3d6b66fd66a33a4ab78e786db4f87a487a32e667460b`. The promotion dry run passed in `20261227T045019564Z-56415-pe1jul` and planned two generated HTML writes, zero removals and 215 unchanged files. The final Site suite passed 42 tests in `20261227T045034934Z-57442-5i6rs5`.
