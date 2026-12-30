# React renderer missing imports

The scan `20261227T044958328Z-31446-45l6uk` included tests, WGPU-only code and assigned editor-input/document archive owners. The direct Architect React startup paths are `🏛️ShellHost/🟦️.tsx:41` to `🛠️ShellHelpers/🏷️labels/🟦️.tsx`, whose new `🗺️manifest.ts` split was absent, and `🏛️ShellHost/🟦️.tsx:34` to `🪢️ElementHosts/🟦️.ts:16,18`, which statically imports IconRenderHost and MediaTransportHost; both import `⏳️HostActivity/🟦️.tsx`.

The manifest label function existed inline in the active retained source `.../c/5e66185ef167/.../🛠️ShellHelpers/🏷️labels/🟦️.tsx:315-325`; exact split source was found on g1-m10 under receipt `20261227T045144580Z-58637-39mj45` (748 bytes, SHA-256 `5b57353bfff7bd7f364e1a70858a14513e0bf989ba8845e20e53fc4ceedf9b88`). Root restored the matching live owner.

HostActivity was absent in the four inspected retained roots and on g1-m10/m16, whose older host components inlined status/error UI. Root independently restored a component and verified React SSR. The exact newly split source was subsequently found on g1-m21 (`20261227T045812201Z-54961-j78qh9`), 1472 bytes, SHA-256 `959b8c5da9d01d6d85293f23eed9d07336f67356399e8cbc25ca17e08337e1e8`; compare with the current live source before any change. The same read reported the remaining three Forms fixture paths missing; the assigned editor owns them. No production source was edited in this audit.

The WGPU-only `🎯️targets/🧊️wgpu/🎞️frame-worker/🔗️linked-artifacts/🟦️.ts` remains absent live (`20261227T052021564Z-62177-hke2ao`), and g1-m10 returned missing (`20261227T052028285Z-63018-tqucp6`). Another worker checked g1-m21 and retained cuts. No canonical copy was established and no substitute was written; this does not assert a failure of the separate React proof route.

Authorized g1-m17 also returned the exact linked-artifacts path missing (`20261227T052838321Z-20879-v5cheq`); no source bytes or digest were available.

The statically imported `🏛️ShellHost/🚪️program-retirement/🧹️unload/🪝️update/🟦️.tsx` was absent live and from four retained roots at `20261227T053218990Z-55960-oj29m7`; g1-m11, m17 and m21 each returned missing (`20261227T053228101Z-57498-5p78ow`, `20261227T053228128Z-57500-1fjcdn`, `20261227T053228150Z-57499-40boe4`). A same-signature live hook exists in `📚️DocumentLibrary/🪝️shell/🟦️.tsx:687-695`: it publishes unsaved/failure and holds updates with `holdUpdateUntil`. That owner imports ShellHost modules at lines 15 and 20-21, so a direct reverse import needs cycle analysis; any shared extraction must preserve both the publish and hold behavior. The older unload parent contains no hook. No edit was made.

`🌐️World3dHost/🟦️.tsx:77,285,456,628` statically imports and uses missing `🖼️picture/🟦️.tsx` for the cancellable picture request/status. It was absent live and from four inspected retained roots (`20261227T054603579Z-3612-79qljr`); m21 reported missing and m10 host-key verification refused. Authorized g1-m17 supplied the exact 1,932-byte owner in `20261227T054615517Z-3862-coqf7v`, SHA-256 `643a96798eb3814b6fe4d1623309235c7392721e08c5a36b310de8dc2cf0fdba`. Its sibling production `🖼️picture/🟦️.ts` exists and exports its request parser and renderer (`20261227T054642509Z-4862-vvt8gw`). No source was changed in this audit.

## Current live browser source scan

Bun parser receipt 20261228T104323074Z-62787-c1snr2 scanned 2,416 renderer engine, 404 OS dev and 119 Play module files, with no missing explicit relative production imports and no parse failures. Two missing imports are test-only fixtures: Paint2dHost navigator-camera/late-poll.json and TiledMapHost tests/fixtures/window-menu.json. The scan does not resolve bare package exports or generated and Vite virtual imports; it is not a full Vite closure or build.

After restoring the mounted surface-action helper, direct Bun imports of the actual Graph surface and root renderer Interpreter both succeeded (`20261228T104224892Z-48993-ofpx2y` and `20261228T104243936Z-53483-orszh2`). Those are execution-level source import checks, not Vite build or loaded browser evidence.

Both actual scoped Play release entry exports and its actual Vite config imported under `SEMIO_PLAY_SITE=programming` and release mode (`20261228T114049193Z-33695-ctxo21`, `20261228T114059681Z-34140-b3inhw`). No configuration callback, artifact capture or Vite build was started by these imports.

Packed host parity source check: the verifier's static host sends no COOP/COEP, uses case-exact file paths, returns actual 404s and serves Wasm as `application/wasm`. The loader uses Web Crypto and expects a secure context. The uncompressed worker path uses streaming Wasm compilation and depends on the Wasm MIME type. This checks local serving and loader requirements. The deployed host was outside this check.
