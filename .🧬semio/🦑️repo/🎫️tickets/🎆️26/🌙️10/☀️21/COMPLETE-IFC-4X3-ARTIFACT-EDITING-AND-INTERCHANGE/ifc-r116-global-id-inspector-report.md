# R116 GlobalId inspector

The inspector displays a valid selected root GlobalId in a read-only selectable input with localized copy control, live feedback and manual-selection fallback. A generation fence handles selection changes, overlapping copy requests and document replacement. Clipboard writes were mocked in the isolated browser.

The candidate inventory pin is `ff0ee41a9c9f6b7637f8274b1fa1883e03f4e669aadb4a649644ea2de8a06b48` (`20261228T082550257Z-81891-kl89yd`). Schema and Chromium verification passed 36 assertions across all three editions, missing/malformed values, language, selection, clipboard failure, races and original export (`20261228T082707219Z-84102-2lpry4`). Loader differs only in the embedded app hash. The superseded candidate must not be used.

The R112-to-R116 six-file plan pin `fc0927b242de0283f8906c3bb6617002b96823a9a2da610dce6bb55ab394dc9a` passed frozen preimage verification without application (`20261228T082641566Z-83374-xa1unf`). The R115-to-R116 two-file plan pin is `ea25045d5af27fabe693f3b75eb4ab3f0740e7d8500842eb86a61aa9f07fc12f`. The optional Firefox BiDi inspector smoke reuses the GlobalId fixture and mocks denied clipboard; syntax check passed (`20261228T082749977Z-85487-u7id87`), but Firefox was not launched. Release gating remains with the coordinator.

## Exact staged release

The eight-file R116 inventory is `ff0ee41a9c9f6b7637f8274b1fa1883e03f4e669aadb4a649644ea2de8a06b48` and totals 6,312,681 bytes. Core deterministic build, strict TypeScript and focused release acceptance passed in `20261228T082656561Z-83766-mump32`. The current focused inspector suite passed 36 assertions including delayed clipboard completion after selection change, a later copy, and document replacement. The 390px accessibility gate passed in `20261228T082736312Z-85095-61vezq`. All 71 regression cases with 693 assertions and all eight targeted sections passed and were independently authenticated in `20261228T083431304Z-97233-t9r1xh`.

The exact R115 predecessor was verified during installation at `20261228T083436713Z-97368-uxl4ou`, then all eight installed files matched the immutable R116 candidate in `20261228T083441087Z-97471-pbhku2`. Stock Firefox 162.0.1 opened the staged files, confirmed the selected read-only GlobalId and the full manual selection fallback after a rejected clipboard request, and exported the original IFC byte for byte. The same run exercised native wall-opening and slab-recess preview and IFC export with independent WebIFC checks. Receipt `20261228T083451931Z-97780-6bdp3z`.

The R112-to-R116 source plan passed a fresh frozen preimage check in `20261228T083502986Z-98084-i8fqjj`. Source application remains pending release of the managed input freeze. The user owns commit and push of the ready Pages files.

The standard Playwright WebKit cache lacks the required executable (`20261228T084115466Z-8773-a8ge26`). The matching ticket-local WebKit 2370 executable authenticated all eight installed files, then its inspector subprocess exited with the previously observed `SIGBUS` before browser navigation (`20261228T084219985Z-10366-owd3r7`). Those attempts produced no WebKit application verdict. The exact Chromium and stock Firefox results above remain available.

A stock Safari fallback used the authenticated loopback publication in `20261228T084407630Z-13845-qqag8c`. Desktop app selection timed out via both Safari’s display name and its bundle identifier before any navigation. The loopback server was stopped. No stock Safari application result is claimed.

The later exact installed Chromium mobile check set a 390px viewport while the localized copy inspector was selected. Both the GlobalId field and copy button stayed within the viewport, and all 39 focused assertions passed in `20261228T085122105Z-29190-poe4zf`.
