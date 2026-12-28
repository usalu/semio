# Runnable IFC proof of concept

The deadline is 14:00 local time on 27 December 2026. A genuine runnable build is the first milestone. Production readiness remains the broader goal.

The proof of concept must boot the real IFC editor, open the authored native wall file, render its geometry, commit a name edit, export native STEP with the precise change, reopen it and export the same bytes. The smoke checks browser, resource and fallback errors and records end-to-end timings for the exercised operations. The default acceptance command retains the broader coverage of history, selection, zoom, blank documents and earlier IFC editions.

```sh
repo tools exec --light bun -- '<ticket>/ifc-pages-acceptance.ts' '<candidate>' --poc
```

Playwright discovered the focused test in run `20261227T031643957Z-39173-17q8kc`. Discovery is separate from execution. The healthy shared native build remains on retained cut `fdbd7fa54d3b`. A remote cache wait for `wit_bindgen` ended and local compilation resumed. Parallel searches are checking authenticated reusable components and smaller first-party routes. The accepted candidate and its digest comparison belong in the Pages checkout at `/Users/ueli/Documents/ifc.semio-tech.com`.

## Lightweight first-party prototype

The static prototype uses the repository's IFC4.3 STEP decoder and writer, typed field changes and representation extraction. Its browser canvas supports orbit and zoom. This establishes the runnable milestone independently of the full native component compilation.

- Chromium opened the authored native wall as a local file, showed its mesh, changed the view by orbiting and zooming, renamed the wall and downloaded a 951-byte IFC document. It loaded the original again, reopened the download and exported byte-identical output. Run `20261227T032325403Z-33334-118dzm`.
- Independent WebIFC 0.0.81 decoded the actual browser download as IFC4X3_ADD2. Across all 16 records, the wall's name was the sole changed value. The wall mesh remained 12 triangles with extents 4 × 0.2 × 3 m. Run `20261227T032334461Z-34550-0j7uct`.
- The isolated staging rehearsal verified exact copies and preservation of pre-existing checkout metadata. It refused a second installation into the occupied rehearsal checkout. Run `20261227T031952605Z-85458-9awfzi`.

## Delivered Pages checkout

The runnable proof of concept was installed at `/Users/ueli/Documents/ifc.semio-tech.com` at 03:26 UTC on 27 December 2026. Its six static files total 4,122,513 bytes. The local `.ifc-poc.json` inventory has SHA-256 `0e446b36333d5b67b03f8acb4e9d176c5b961dd9e6a2fe3ac9394808587d99b3`. Publication run `20261227T032656456Z-73344-fkc9w5` copied and hashed each file. Git status listed only the seven new build and inventory files.

Chromium repeated the full prototype smoke against the actual Pages checkout in run `20261227T032703999Z-75533-4k57xl`. WebIFC independently checked that run's download in `20261227T032716424Z-78707-o95chl`. A separate Chromium mobile-size check selected German, held layout at the 390 px viewport width and opened the authored IFC in run `20261227T032542104Z-58370-qu5qni`. The prototype incorporates native IFC4.3 file interchange and the interactive TypeScript preview. The full component-based release remains in progress under the separate native build.

The second checkout revision was installed at 03:31 UTC with the authored wall as its built-in sample. Export waits for a pending typed edit, and a refused name preserves the last accepted snapshot. The prototype's browser test passes the rapid Apply-to-Export action and the rejected input case. Run `20261227T033027630Z-27422-dx7xns`. The guarded updater replaced only files matching the first installed inventory. Its isolated rehearsal verified rollback on an unowned file collision in run `20261227T033038596Z-30708-e2x92a`.

The second revision's six static files total 4,120,757 bytes, with inventory SHA-256 `6e7ca88274dd6c700af29d4679e59732742bc598b3407bc8e62b099c79d94791`. Publication run `20261227T033108793Z-36487-y3siih` installed the revision. Chromium smoke `20261227T033124685Z-40094-0e0nw7` and WebIFC oracle `20261227T033139068Z-44134-8zk184` verified it directly from the checkout.

The one-command prototype build reproduced all six second-revision files byte for byte. Receipts `20261227T033346972Z-74400-9nmw35` and `20261227T033354412Z-75829-bznnqe`. The [prototype implementation record](ifc-prototype-implementation.md) includes the command.

## Third Pages revision

The third revision was installed at 03:52:35 UTC in publication `20261227T035235439Z-78633-prsxhb`. Its six static files total 4,126,714 bytes. The local inventory SHA-256 is `71b53b397fbc9ecd97626d969cdfea18832c3d7735447ca501e41368c8bfb7f8`. Import, preview extraction, validation and export report progress and can be cancelled. Choosing a new input invalidates an outstanding open operation. The last valid preview and model remain available while an open is underway.

Chromium verified upload, orbit, zoom, Name editing, export and reopen directly from the Pages checkout in `20261227T035244519Z-80600-ikxxx9`. Cancellation and superseded open passed `20261227T035244519Z-80601-675xem`. A separate browser test verified the refused Name and Apply-to-Export serialization in `20261227T035209232Z-73789-rstlyi`. WebIFC checked the downloaded model in `20261227T035301420Z-83425-n8clln`, including all 16 records except the intended Name edit, the IFC4X3_ADD2 schema, 12 triangles and 4 × 0.2 × 3 m bounds.

Chromium verified explicit German language selection, IFC upload, visible preview and zero horizontal overflow at 390 px in `20261227T035542293Z-12868-k4k8sc`.

## Fourth Pages revision

The fourth revision was installed at 03:59:32 UTC in `20261227T035932184Z-53144-3vcah2`. Its six files total 4,128,387 bytes, with inventory SHA-256 `1a355486372c45f16ee439e1f24acac61b6743ec4f987f66edb27902a94ac008`. File and sample reads now use cancellable UTF-8 streaming with fatal decoding. A malformed byte inside an otherwise valid IFC string is refused, and a subsequent valid open still succeeds. The existing model stays available.

Chromium verified cancellation, malformed input and recovery directly in the Pages checkout in `20261227T035942519Z-54828-gg87tw`. The preview test now excludes the canvas border when counting model pixels. It observed 66,865 model pixels and passed orbit, zoom and exact reopen in `20261227T035942515Z-54830-xycndz`. WebIFC verified that exact download in `20261227T035952740Z-56945-bnasmb`. A fresh build reproduced all six files byte for byte in `20261227T035928439Z-52390-p6beah`.

## Fifth Pages revision

The fifth revision was installed at 04:07:46 UTC in `20261227T040746229Z-41977-rj0rto`. Its six files total 4,122,391 bytes, with inventory SHA-256 `82b80103cdf5742a4d7651e6c8614fe7d3090236ba8c185bca51fdb10644c59e`. Name editing now admits the exact IFC declaration iteratively, so valid supplementary Unicode characters are no longer truncated by an HTML code-unit limit. Export consumes the bounded writer stream and only creates the download after successful completion.

Chromium verified a 255-scalar Name, a multi-chunk export, byte-identical reopen, cancelled export and retry directly in the Pages checkout in `20261227T040757591Z-43849-lna5j0`. The ordinary wall preview and export passed `20261227T040757589Z-43851-syg1lc`. WebIFC independently verified the candidate's actual long-name download and its model geometry in `20261227T040741965Z-41439-ehkcx3`; the ordinary export passed `20261227T040733661Z-39583-1n0iw0`.

## Sixth Pages revision

The sixth revision was installed at 04:15:03 UTC in `20261227T041503377Z-19565-u7d8ix`. Its six files total 4,122,566 bytes. The local inventory SHA-256 is `3c464740884796f790151503ff0dfe5f33662d923e76a4725e0101bd98df4434`. The initial page now has a main landmark and multilingual HTML language metadata. The user still chooses English or German explicitly before the editor appears.

The installed language picker and German editor passed axe at 390 px in `20261227T041515626Z-21930-c9rtzf`. Chromium verified preview, orbit, zoom, Name editing, export and reopen directly in the checkout in `20261227T041515639Z-21931-tde8r2`. WebIFC verified that exact output in `20261227T041551980Z-28293-25n6sz`.

## Seventh Pages revision

The seventh revision was installed at 04:27:23 UTC in `20261227T042723923Z-50766-crrca2`. Its six files total 4,126,610 bytes. The local inventory SHA-256 is `6bb0d0006a5ec7137e507060f74fea8d63f8a14ee40456e08400cd390f80f9aa`. The prototype shows distinct colors for directly styled IFC items and applies the supplied transparency.

Chromium verified separate warm and cool pixels, opacity, Name editing and reopen directly from the Pages checkout in `20261227T042823081Z-52999-riowh7`. WebIFC verified the actual edited download retained both RGBA groups and their twelve triangles each in `20261227T042918653Z-70285-pbrg4u`. The unstylized wall acceptance also passed in `20261227T042822400Z-52997-praary`.

## Eighth Pages revision

The eighth revision was installed at 04:31:39 UTC in `20261227T043139424Z-95384-9h751y`. Its six files total 4,134,918 bytes. The local inventory SHA-256 is `1d22052ad69d3805850398246b42dffa921a3feb3e5574852228af36f9cd3da2`. Undo and Redo replay the first-party IFC edit history. A new accepted file starts its own history.

Chromium verified that Undo exports byte-identical initial IFC and Redo exports byte-identical edited IFC. It also checked redo invalidation after a new edit, reset on file reopen, split-chunk Unicode export, and cancellation. The candidate passed both tests with 30 assertions in `20261227T043117085Z-91416-6hb9qq`. Strict TypeScript passed `20261227T043125208Z-92937-xi6kiv`, axe passed `20261227T043134005Z-94535-302kd2`, and WebIFC verified the styled export in `20261227T043134005Z-94538-6so0zo`.

Both browser tests also passed directly in the Pages checkout in `20261227T043151979Z-97693-41k0u1`.

## Ninth Pages revision

The ninth revision was installed at 04:39:38 UTC in `20261227T043938694Z-87879-72f85c`. Its six files total 4,136,901 bytes. The local inventory SHA-256 is `d1f2a75c74e9d4d61b83d08c1fc4a5974bdfa3fd8ddd7771bf931051327ca84c`. Clicking a face selects its IFC product and outlines the selected geometry. Dragging orbits the view without changing selection.

Chromium verified viewport selection, pointer orbit, zoom, Name editing, exact export and reopen directly from the Pages checkout in `20261227T043952767Z-90596-n8uo40`. WebIFC and Three.js verified the actual edited download, including the independent centre-ray intersection, in `20261227T044021151Z-94380-h29zmw`. The existing browser edit and history tests passed 30 assertions on the ninth candidate in `20261227T043910163Z-83012-5aevb9`. Strict TypeScript and the 390 px German axe audit passed in `20261227T043825572Z-72274-mctm2a` and `20261227T043825565Z-72276-s5z3vt`. Git status still lists only the seven new build and inventory files.

A clean rebuild reproduced all six installed files byte for byte in `20261227T044801188Z-75736-vczsgv`. The 8,112-triangle curved beam observed a median 3.20 ms canvas orbit callback on this host. [Timing record](ifc-interchange-timing.md).

## Tenth Pages revision

The tenth revision was installed at 04:58:06 UTC in `20261227T045806875Z-97466-7klhej`. Its six files total 4,143,448 bytes. The local inventory SHA-256 is `05a5752e49cf9152c0f64617b3c211340845a9d437726f5c7b761a979cab5da7`. English and German controls now open a selected IFC type's supported triangulated geometry in the viewport. The placed model remains independently available. The visible status names the type and reports that this preview omits materials, textures and closed-solid verification.

Chromium verified the official unattached boiler with the former candidate failing at the absent preview control in `20261227T045746080Z-89149-i6ct2v`. The new candidate passed all three browser tests and 44 assertions in `20261227T045746104Z-89150-mduovt`. The actual Pages checkout passed the same tests in `20261227T045813195Z-99617-oxjqa3`. The type workflow verified disk upload, cancellation, visible geometry, locale change, returning to the empty placed view and equal exports before, during and after preview. Strict TypeScript passed `20261227T045740095Z-87185-28ry9f`. The independent WebIFC source check is recorded in [the type preview report](ifc-type-preview-implementation.md).

## Eleventh Pages revision

The eleventh revision was installed at 05:06:05 UTC in `20261227T050605136Z-86779-du919f`. Its six files total 4,148,912 bytes. The local inventory SHA-256 is `50653e3333f9131aeebb7f6b9b0743d8c05d2717d7a69a18071f98da1a88e9dc`, with all six installed files independently verified in `20261227T050612174Z-88800-go4giw`.

The large-model viewport projects, orders and paints in cancellable frame slices. It keeps the last completed frame visible during the next draw, coalesces subsequent camera changes and performs viewport selection against the published frame. No triangles are dropped. Chromium and WebIFC independently verified a 129,792-triangle test scene. The full candidate passed four browser tests and 49 assertions in `20261227T050538100Z-77093-avi3ap`. See [large-model rendering and measurements](ifc-large-preview.md).

The actual Pages checkout passed all four browser tests and 49 assertions in `20261227T050612171Z-88799-7xqx1m`.

## Twelfth Pages revision

The twelfth revision was installed at 05:09:35 UTC in `20261227T050935254Z-63378-nr55sx`. Its six files total 4,151,489 bytes and independently match inventory SHA-256 `20045d1f40566977fa0777691b5d72d149603d1374313091e197b096a10ac34b` in `20261227T051150429Z-13833-mzsqjx`.

The entity editor now supports its IFC-declared Name, Description, ObjectType and Tag where present. Description accepts multiline edits, and optional fields can be unset. Undo and Redo replay individual field transactions. Chromium verified all four browser workflows and 64 assertions directly from the Pages checkout in `20261227T051001588Z-73169-0mor7g`. Independent WebIFC verified the actual edited file retained all 16 records and changed exactly the three intended fields, including the multiline description, in `20261227T050907788Z-53379-29n6bg`. Strict TypeScript passed `20261227T050835220Z-41822-34wkif`, and the German 390 px axe check passed `20261227T050929656Z-61718-gmvauc`.

## Thirteenth Pages revision

The thirteenth revision was installed at 05:14:05 UTC in `20261227T051405970Z-29875-10z1yq`. Its six files total 4,173,690 bytes and independently match inventory SHA-256 `741ecbec8f0b9112f20f5ce66e8030a6593b5163a2768a81d28d89e42e1dbd04` in `20261227T051413282Z-30276-20s3jw`.

The type preview now renders direct IFC pixel textures with attested triangle-corner correspondence. It reports unsupported texture transforms and leaves their geometry visible. Chromium verified actual pixels and all six browser workflows with 72 assertions directly in the checkout in `20261227T051413282Z-30275-854rnt`. WebIFC and PNG independently matched all four texture corners and six UV indices in `20261227T051354946Z-29448-a67qvq`. Strict TypeScript and the German 390 px axe audit passed `20261227T051308851Z-27043-i3l6yt` and `20261227T051354948Z-29449-v276ul`. See [the texture preview record](ifc-texture-preview-render.md).

## Fourteenth Pages revision

The fourteenth revision was installed in `20261227T051732569Z-41017-i0mtin` with six files and inventory SHA-256 `c073746aa4bc3684ab1420addd45676699fd2cdb20eebf745006176cdf6cb6cd`. The entity selector now shows pages of up to 256 results and can preserve a selected entity outside the page. Search accepts an IFC ID, type or name. The previous revision produced 322 DOM options for the neutral fixture and failed the bound in `20261227T051543579Z-35260-soxa98`. Independent WebIFC verified all 320 IFC groups and the two tested identities in `20261227T051717224Z-40282-vrm106`. Chromium verified the exact checkout in seven tests and 80 assertions in `20261227T051740737Z-41477-ja30nq`. Strict TypeScript and the German 390 px axe audit passed `20261227T051647236Z-38574-6dd1o4` and `20261227T051653220Z-38976-7kczlx`.

## Fifteenth Pages revision

The fifteenth revision was installed at 05:21:03 UTC in `20261227T052103238Z-51973-q8wcdg`. Its six files total 4,178,179 bytes and independently match inventory SHA-256 `7a19cac0d68183999644403c8e7df3e98af4554afe0d7eeffa54c1499bc82c66` in `20261227T052110668Z-52348-sg0o7e`.

Direct pixel textures now work on placed IFC geometry as well as explicitly opened type geometry. Browser preparation captures one texture graph per preview. Chromium verified both placements, transform refusal, text edits, search, undo and the large viewport directly from the Pages checkout in seven tests and 82 assertions in `20261227T052110666Z-52349-791dn1`. WebIFC and PNG verified the placed fixture's two triangles, six UV corners and all four texture colors in `20261227T052056187Z-51463-mqpyp7`. Strict TypeScript passed `20261227T052031059Z-50131-uk1wfj`.

## Sixteenth Pages revision

The sixteenth revision was installed at 05:27:38 UTC in `20261227T052738947Z-73562-gje23u`. It added a dedicated edition worker and seven output files totaling 7,399,935 bytes. The local inventory SHA-256 was `5af614c10b9dce07766f76f1982fb0436136762b899d6ff5bafa21af0c7282f5`. The prototype reads the actual Part 21 header, then uses the separate IFC4 and IFC2x3 readers and geometry projectors. Those editions initially displayed geometry and exported the original bytes. Chromium verified that cancelling worker initialization retains the prior model and retry opens the file. The installed files matched their inventory in `20261227T052747299Z-73932-2bahhw` and passed all nine browser tests in `20261227T052747432Z-73934-wx6hfr`.

## Seventeenth Pages revision

The seventeenth revision was installed at 05:32:48 UTC in `20261227T053248436Z-93159-5jhey2`. Its seven files total 7,456,779 bytes and independently match inventory SHA-256 `5d4c152b570c096f1db96b7d7f6461a58423d197f7a99adcf42498f7386eb56c` in `20261227T053255877Z-93768-3lyv0f`.

The IFC4 and IFC2x3 workers now support edition-declared Name editing, undo, redo, export and reopen. A cancelled worker operation discards the worker and restores from original input and acknowledged edit commands on demand. WebIFC independently verified the actual browser downloads changed only the intended IFC4 and IFC2x3 Name fields among 52 and 17 records in `20261227T053237076Z-92082-ml0vso`. Chromium verified both edition workflows and cancelled export recovery in `20261227T053211168Z-90152-5c31re`. Strict TypeScript and German 390 px axe passed `20261227T053204931Z-89688-1tsekx` and `20261227T053211170Z-90151-sti1qx`.

The actual Pages checkout passed all ten browser tests and 115 assertions in `20261227T053255875Z-93767-er12l6`.

## Eighteenth Pages revision

The eighteenth revision was installed in `20261227T053823462Z-26081-f7wwj1` with seven files totaling 7,463,026 bytes. Its verified inventory digest was `6884ef265c0e0d668d40bec8a93ad4ee055c35fa4618094b66b688a9b2b3a82c`. Document metadata supports editing the STEP `FILE_NAME` name in IFC4.3, IFC4 and IFC2x3. It shares the same undo order as entity editing. WebIFC verified only that header field changed, with all data records preserved, in `20261227T053755965Z-22949-353m4s`. The installed checkout passed 12 tests and 146 assertions in `20261227T053831044Z-27077-nw0xzm`.

## Nineteenth Pages revision

The nineteenth revision was installed in `20261227T054154287Z-45825-m0bunf` with seven files totaling 7,468,462 bytes and verified inventory digest `880b0341905062154feee5fd316ca0aaf621da8a3f795d12f45c11b60781fae1`. Users can create a blank document in an explicitly selected IFC edition, with a fresh history. WebIFC opened all three downloaded editions with zero data instances in `20261227T054147449Z-45385-jdtk2o`. The installed checkout passed 13 tests and 163 assertions in `20261227T054203315Z-46276-cfdlq3`.

## Twentieth Pages revision

The twentieth revision was installed at 05:45:36 UTC in `20261227T054536642Z-57659-sldbp2`. Its seven files total 7,478,948 bytes and independently match inventory SHA-256 `d06bb1f0f157b91f450cee653cd22a5ef050fd53890fb776155374973459e2f7` in `20261227T054544832Z-58121-pa280d`.

Supported IFC4.3 wall extrusions now offer a typed depth edit. The inspector proves a single direct ownership chain, refuses shared geometry and previews the proposed graph before publication. Undo and redo restore both IFC bytes and viewport pixels. WebIFC independently verified the one changed depth among 16 records and the updated 4 × 0.2 × 4.5 m mesh in `20261227T054528883Z-57333-gcrdku`. The actual Pages checkout passed 14 browser tests and 173 assertions in `20261227T054544837Z-58120-wb9m16`. Strict TypeScript and the German 390 px axe check passed `20261227T054452232Z-55378-5b2gau` and `20261227T054500176Z-55795-9sd3gq`.

## Twenty-first Pages revision

The twenty-first revision was installed at 05:50:29 UTC in `20261227T055029895Z-72538-77e6g2`. Its seven files total 7,492,104 bytes and independently match inventory SHA-256 `9d5c4790b093e23ff49b488a148b4243dea1ae904718fa724ba01f07d9bbadef` in `20261227T055039530Z-73101-yy9lam`.

A blank IFC4.3 document can now author one localized, spatially contained rectangular wall in a single transaction. Construction includes project, metre units, context, site, building, storey and containment. Browser geometry and selection appear after the authored graph passes inspection. Undo and redo can traverse both wall creation and extrusion resizing while keeping the IFC and viewport in sync. WebIFC independently verified the actual 25-record browser export, placement, containment, nine distinct GlobalIds and 12 triangles with dimensions 5.2 × 0.25 × 2.8 m in `20261227T055020891Z-72196-rjraen`. The exact Pages checkout passed 15 browser tests and 190 assertions in `20261227T055039530Z-73102-e45e6v`. The GlobalId encoder matched the buildingSMART example and independent base64 grouping in `20261227T054929476Z-69609-ldfbpt`. [IFC GlobalId specification](https://standards.buildingsmart.org/IFC/DEV/IFC4_3/HTML/lexical/IfcGloballyUniqueId.html).

## Current Pages revision

The twenty-fifth revision was installed at 06:05:40 UTC in `20261227T060540124Z-18824-d0nys0`. Its seven files total 7,517,745 bytes and independently match inventory SHA-256 `a53c3f001a53a7fc52bfcbb649343e4678a47964cd95b28c513aeada1a37e87e` in `20261227T060549910Z-19293-j0az1c`. Intermediate revisions 22–24 were candidate builds.

Users can explicitly save and restore an IFC draft in local browser storage, including undo and redo history. The viewport draws supported IFC indexed per-face colors and displays inspectable diagnostic codes with IFC identities. Its controls support keyboard orbit and zoom, pan, fit and two-finger touch gestures. Chromium verified all four additions and the existing IFC workflows in the installed checkout with 20 browser tests and 220 assertions in `20261227T060549922Z-19292-1bzv7s`. Strict TypeScript and German 390 px axe passed `20261227T060351611Z-13177-q17d89` and `20261227T060412375Z-14178-2pjc9h`. Independent WebIFC verified the authored indexed color palette, indices and triangles in `20261227T060201883Z-7659-5ajwlq`.

## Proof build r26 and r28

Revision r26 was staged at 06:15 UTC Dec 27 with native IFC file drag and drop, occurrence text property editing, and display of the official filleted I-profile column. Receipt `20261227T061526671Z-42190-1dpdhx`; independent seven-file verification `20261227T061537558Z-42467-1trkgp`. The updated property was exported from Chromium. WebIFC 0.0.81 independently resolved the authored occurrence, property set and `IFCIDENTIFIER` and found precisely the intended text changed across 19 records in `20261227T061502258Z-41493-1hmruj`. A shared property stayed read-only in the browser. The official I-profile browser test passed in `20261227T061514817Z-41876-618fv2`. One run of the large-model test timed out in the complete suite. The same test independently passed at the staged checkout in 10.76 seconds in `20261227T061904832Z-47779-cm78gh`.

Revision r28 was staged at 06:23 UTC Dec 27. It adds multiple IFC4.3 walls with explicit storey-relative X and Y in metres, reversible containment edits, and the verified straight-axis subset of grid placement. The official grid example has 35 meshes, with one grid-curve diagnostic. The browser verified that selected column #293 actually changes viewport pixels. See [the grid implementation](ifc4x3-grid-placement-implementation.md).

- Build `20261227T062154274Z-51896-gx923o` and strict TypeScript `20261227T062154276Z-51897-tmuad2`.
- Frozen candidate passed 24 browser tests and 247 assertions in `20261227T062225605Z-52820-hsmhij`, plus the independently run 129,792-triangle viewport test and five assertions in `20261227T062306226Z-53943-0virsq`. The German wall form, editor and language selector passed axe at 390 px in `20261227T062248575Z-53527-ilgucj`.
- WebIFC independently verified 36 records, two 12-triangle walls, shared storey #14, relationship #25 and the unchanged original records except for the expected appended containment reference. IFC bounds in metres were `[[-2,-0.1,0],[2,0.1,3]]` and `[[7,3.85,0],[9,4.15,2.5]]` in `20261227T062215015Z-52568-x13x4h`.
- Pages install `20261227T062331232Z-54648-e3jwp8`. All seven output files match the tested candidate and contain 7,550,604 bytes. Manifest SHA-256 `04e68869c1a382a0a31d4419ebb01cf8588f63ad102dcc10664d90de8547c85e` in `20261227T062340293Z-54927-mfa7cn`. Three direct checkout smoke tests, 20 assertions in `20261227T062340307Z-54928-6dbknl`.

A separate native component build is in progress. No commit or push was made.

## Proof builds r29 and r30

Revision r29 added an orthographic two-point distance tool for placed IFC4.3 geometry. The tool resolves the displayed triangle at the click position, converts interpolated depth back to IFC world coordinates, and keeps measurement points through view changes. Keyboard users can move the camera and select the center reticle. Changing the source clears the measurement. The neutral distance vector and independent Three.js projection verified 2 m on the sample wall. The official indexed line-and-arc beam also rendered and highlighted its authored product. See [the indexed profile report](ifc4x3-indexed-profile-implementation.md).

- Build `20261227T062758908Z-61765-4yalqh` and strict TypeScript `20261227T062758908Z-61764-dbus85`.
- 26 browser cases and 259 assertions in `20261227T062922312Z-63882-05wrlk`, plus the large-frame case and five assertions in `20261227T062952276Z-64751-syq4yy`. The expanded German measurement controls passed the 390 px axe check `20261227T062922312Z-63883-d8cs4a`.
- Pages install `20261227T063027886Z-65555-iejgri`, seven files with manifest SHA-256 `ce66b34332de35edb8436d8baef5216677b6efacd743b4c083b2121dabd09041`.

Revision r30 displays the language chooser with a 974-byte script (518 bytes under local gzip). No editor or worker script is requested before an explicit choice. Loader, editor and worker URLs carry matching content versions. The working Chromium regression aborts the first editor request, then retries successfully using a fresh module URL. Production bundling reduced app JavaScript from 4,280,784 to 3,295,587 bytes and earlier-edition worker JavaScript from 3,266,059 to 2,735,612 bytes. Local gzip independent sizes for the updated modules are 446,958 and 220,383 bytes in `20261227T063147750Z-67325-0man5i`.

- Build `20261227T063131428Z-66947-k7d48i` and strict TypeScript `20261227T063131429Z-66946-2q3vjy`.
- Staged in `20261227T063505045Z-89391-dtqtmj`. All eight file bytes match the frozen candidate and total 6,049,129 bytes, manifest SHA-256 `09451ef445e42ebd953eff975c9c34578dbca251ef105e715a38c2127446e1d8` in `20261227T063514612Z-90913-0onunh`.
- The actual checkout passed 27 browser cases and 271 assertions in `20261227T063514736Z-90912-lbwas6`. The independently run frozen-candidate large preview passed five additional assertions in `20261227T063444769Z-86723-jiqpnc`. German phone accessibility passed in `20261227T063232821Z-68629-g973bb`.

The managed offline Hub lock repair completed with receipt `20261227T062039940Z-50146-y4yiyl`. The native descriptor producer is still working through live graph inventory.

## Proof build r31

Revision r31 expands existing occurrence property editing to typed booleans, integers, reals and the supported IFC length, area and volume declarations. Text property controls remain available. Measurements display their IFC type and explicit unit reference; edits preserve those fields and the original ownership. The editor accepts a German decimal comma and refuses fractional integers, values outside signed 64-bit integer range, non-finite reals, underflow to zero and nonpositive positive-length values. Shared property sets still require a separately authorized editing flow.

- Build `20261227T063658649Z-1125-lpha90` and strict TypeScript `20261227T063658651Z-1124-uhjb4e`.
- Candidate 28 browser tests and 287 assertions `20261227T063930143Z-8746-y4g2ok`, plus one large preview test and five assertions `20261227T064024358Z-11380-4uydtd`. German mobile accessibility passed `20261227T063930139Z-8747-qe5rw0`.
- WebIFC 0.0.81 independently verified all 22 records and the exact three nominal values. The metre override remained #22 in `20261227T063930139Z-8748-m2od5g`. A separate browser run verified invalid-entry preservation and byte-exact undo and redo in `20261227T063909492Z-7594-apve64`.
- Installed `20261227T064110257Z-13764-hr01qr` and independently verified eight files totaling 6,053,599 bytes. Manifest SHA-256 `136fc0034c80835408d7bb15cc7adaaf25b98c1caff161983a24b5c5e1740089` in `20261227T064122592Z-14479-hkjmyw`. Checkout smoke tests passed three cases and 37 assertions in `20261227T064122533Z-14478-69d3yy`.

The indexed-profile Boolean operand work is present. The official slab opening-subtraction warnings remain. See [the opening investigation](ifc4x3-opening-boolean-investigation.md).

## Proof build r34

Revision r34 adds product isolation, byte-identical IFC4.3 export while no edits are applied, and bounded spatial picking for large previews. Isolation fits the displayed product and restores the prior camera and viewport when closed. The IFC export keeps its input filename, comments and line endings before editing, after undo to the original, and after undo on a restored draft. Edited exports still use the schema-specific IFC writer with progress and cancellation. WebIFC 0.0.81 decoded the individual browser exports and verified that only the expected wall Name changed across 16 records in `20261227T064636656Z-29535-bdrhcf`.

The large-frame spatial index is built cooperatively from the same painted faces and preserves painter order. It retains at most 16 tile entries per face and one million total tile references; wide or excess faces remain eligible through a single fallback entry each. A neutral 16,387-face comparison against independent Three.js gave the same selected faces, evaluating five or six candidates per measured position. Receipts `20261227T064853313Z-39574-49vhl1` and `20261227T065057362Z-48961-cx5ll4`. This is a candidate-count measurement on that fixture.

- Built `20261227T064853331Z-39573-52jc8b` and passed strict TypeScript `20261227T064853313Z-39571-bvxuzw`.
- Frozen candidate 30 browser cases and 307 assertions `20261227T065040412Z-47459-2hfjy6`, plus the 129,792-triangle test and six assertions `20261227T065142810Z-52499-mfdmy5`. The latter exercised a real viewport click and selected a beam. German 390 px axe `20261227T065040617Z-47458-3r3u1m`.
- Installed `20261227T065225172Z-55484-21qic2`. Eight exact files, 6,056,688 bytes, manifest SHA-256 `f7b0e003a0145e333a1ef455f56cc836f108734f308be20fb4ad76414f3435a5` in `20261227T065236763Z-56501-evz93b`. Checkout smoke `20261227T065236437Z-56499-0l5gvv` passed three cases and 32 assertions. Read-only Git status `20261227T065236403Z-56498-3gy4fs` shows eight untracked files plus the inventory, with no commit or push.

## Proof build r35

Revision r35 adds fixed top (XY), front (XZ), and right (YZ) views. Fit keeps the current fixed direction while clearing pan and zoom. Orbiting leaves the fixed view and geometry selection stays active. The browser test checked actual painted axis proportions against the independently measured 4 × 0.2 × 3 m wall.

- Build `20261227T065444043Z-66292-ofmrxk`, strict TypeScript `20261227T065444043Z-66293-hmpetu`.
- Frozen candidate 31 browser cases and 324 assertions `20261227T065633218Z-74648-4tghfl`, plus the large preview and indexed pick case and six assertions `20261227T065759068Z-81051-v7j6hn`. German mobile accessibility passed `20261227T065633217Z-74649-cs6395`.
- Staged `20261227T065841911Z-84404-7694ns`, verified all eight files and 6,058,169 bytes with manifest SHA-256 `6339406b6ef05dc5b310f537c4dd11b9c7654682ebb77de5b8b75f6daf0ca766` in `20261227T065946174Z-88936-0kgrdu`. The direct checkout passed three smoke cases and 37 assertions in `20261227T065946183Z-88937-dzk8pe`.

## Proof build r38

The staged editor opens a single STEP IFC member from IFCZIP and retains the member's source name for download. IFC4.3 text-only edits preserve untouched source bytes. Positional section cuts retain either side of the chosen axis and preserve source text and texture coordinates. An unknown Pages route offers a bilingual recovery page with a link back to the editor.

- Frozen build `20261227T072536838Z-1008-c6bxde` and strict TypeScript `20261227T072536846Z-1009-kbedoc`.
- Exact candidate browser verification passed 36 cases and 358 assertions in `20261227T073020361Z-15633-gqbloh`, plus six assertions on the 129,792-triangle viewport in `20261227T073100463Z-17962-xaw6gp`. German mobile accessibility passed `20261227T073121426Z-19170-im79dy`.
- Staged `20261227T073129708Z-19506-uilrn8`. All eight installed files match the tested candidate byte-for-byte, totaling 6,063,522 bytes. Inventory SHA-256 `603dd64f122eb762b077f76495409cacff05bc1b5bfdedbda67cb098b2aa9021` was verified in `20261227T073140112Z-20137-jqbyul`.
- The direct Pages checkout passed six browser cases and 46 assertions in `20261227T073140121Z-20138-7sba9l`, covering section clipping and cancellation, IFCZIP editing, source fidelity through history, and recovery from an unknown URL.

## Proof build r41

The geometry inspector edits the parent-relative X, Y and Z of independently owned IFC4.3 local placements with history and preview. The exact WebIFC oracle confirms the transformed displacement, stationary neighboring wall and only one changed point. Scalar geometry and coordinate edits also preserve untouched original STEP source. Section clipping preserves coordinate precision when the geometry is far from the origin.

- Frozen build `20261227T073746959Z-65478-mcr6qr` and strict TypeScript `20261227T073916572Z-73925-r0olbz`. Placement evidence is recorded in [the local placement report](./ifc-local-placement.md).
- Exact candidate browser verification passed 37 cases and 372 assertions in `20261227T073751713Z-66120-4ft4xn`, with the far-origin case and nine assertions in `20261227T074006243Z-76538-88k9x2` and large viewport case and six assertions in `20261227T073916576Z-73923-2h0fek`. German mobile accessibility passed `20261227T073916571Z-73924-gourtb`.
- Staged `20261227T074100623Z-79025-3nddgk`. Eight published files totaling 6,067,916 bytes match the frozen candidate. Inventory SHA-256 `eca0d581a45f30de1321b7e97fce18d2e0f5d3c0efe3284565131e9b481560c7` verified in `20261227T074127766Z-79872-txy6wm`. The Pages checkout passed three direct cases and 35 assertions in `20261227T074127771Z-79873-fy0u09`.

## Proof build r42

The on-demand IFC4.3 hierarchy presents project spatial and assembly membership, selects occurrences in the regular inspector, and reflects editing and history. See [the spatial-browser evidence](./ifc-spatial-browser.md).

- Frozen build `20261227T074100779Z-79026-wqt52i` and strict TypeScript `20261227T074100846Z-79027-pr6101`. Chromium and the core spatial test passed 41 cases and 404 assertions in `20261227T074245592Z-81844-ghblpq`. The separate large model passed `20261227T074331536Z-83249-z4ud44`, and mobile axe passed `20261227T074314485Z-82759-3q0d1n`.
- Staged `20261227T074400947Z-83926-n09l6d`. Eight files totaling 6,073,705 bytes matched the frozen build in `20261227T074732484Z-92568-uab4mc` with inventory SHA-256 `6a98c29e4f99ff7072af45d087d56730d3c7847a200855e5c3ab6bf5bb40bb62`. Four direct checkout cases and 41 assertions passed `20261227T074418377Z-84414-lz34h4`.

## Proof build r44

The editor can download the exact edited STEP as an IFCZIP. It writes one UTF-8-named member with a verified CRC and uses raw DEFLATE when it shrinks the source. The browser can then reopen the archive.

- Frozen build `20261227T074637992Z-89571-x5lkqp`, strict TypeScript `20261227T074637993Z-89572-kmqsbt`, and independent fflate ZIP suite plus existing shared framework contract 5 cases and 43 assertions `20261227T074637995Z-89573-kgyhmd`.
- The frozen candidate passed 41 Chromium cases and 406 assertions in `20261227T074644603Z-89822-zy3zyc`, the 129,792-triangle viewport case and six assertions in `20261227T074732731Z-92591-6bvdwb` and German mobile axe in `20261227T074644499Z-89823-ayzdd6`.
- Staged `20261227T074813748Z-94633-j6vc5q`. Eight files and 6,077,487 bytes were verified exact in `20261227T074926893Z-98199-ijuzxa` using inventory SHA-256 `bb817c6188b2d0e9bddc87e7a0296d3e08dc028189835d674d0796ac768ef473`. The direct installed IFCZIP, hierarchy and exact-download tests are in `20261227T074926889Z-98197-3jh0g7`.

## Proof build r47

The demo wall can move even though its original axis is shared. The editor redirects its local placement to private copied geometry definitions and preserves the references owned by the project context and extrusion. IFC4.3 can refine relational opening geometry with cancellable, higher-budget projection. The official slab fixture renders both authored cuts after refinement. Cancellation keeps the previously published preview, and export retains the exact IFC source.

- Frozen build `20261227T075324840Z-14662-sno41l` and strict TypeScript `20261227T075413140Z-18136-ca8ios`. Frozen Chromium passed 42 cases and 423 assertions in `20261227T075413120Z-18135-ng82po`. Large viewport passed `20261227T075541490Z-24915-5po7t9`. German mobile axe passed `20261227T075413114Z-18134-kf7d35`.
- Independent WebIFC verified shared-axis placement isolation `20261227T075059951Z-3396-046xfk`. Hardened IFC4.3 opening and Boolean regression core passed `20261227T075312222Z-13520-118hos`. The actual slab's expected cut volume and independent Three.js result are recorded in [the opening investigation](./ifc4x3-opening-boolean-investigation.md).
- Staged `20261227T075615008Z-27334-ekhco4`. All eight files match the frozen candidate and total 6,083,027 bytes. Inventory SHA-256 `f7e11496fbcde63cf85238de8954f36619e77976af5d3e254f8f581f5c0a573f` verified in `20261227T075635540Z-28998-63t226`. Four direct checkout browser cases and 46 assertions passed `20261227T075635542Z-28997-o033ir`.

## Proof build r51

The editor authors custom occurrence properties as native IFC relationship and property-set records. It applies append, undo and redo without replacing the active geometric preview. Draft storage recovers from WebKit's IndexedDB Blob refusal by using atomic byte-chunk storage. The build also verifies that the markup includes every declared static editor control.

- Frozen build `20261227T081104118Z-90965-vzb8h7` and strict TypeScript `20261227T081125054Z-91278-3thiwt`. Chromium plus the markup test passed 44 cases and 441 assertions in `20261227T081125057Z-91277-uvoh98`. Large viewport passed `20261227T081311590Z-95815-ca2fyh`, and German mobile accessibility passed `20261227T081125054Z-91279-sqee8e`.
- Independent WebIFC validates the authored occurrence set and values in `20261227T080102021Z-48622-rwc74j`. The neutral property authority and cross-browser evidence are in [the custom property report](./ifc4x3-custom-property-authoring.md) and [the browser draft check](./ifc-cross-engine-drafts.md).
- Staged `20261227T081334347Z-96757-cw7yuz`. The eight files match the tested candidate and total 6,097,101 bytes. Inventory SHA-256 `cf43618f3990525b7c710938eb481f5fe3243a44390a9e86cb69d1c36a271604` verified in `20261227T081358563Z-97847-ydsizz`. Direct Chromium passed three cases and 33 assertions in `20261227T081358577Z-97849-3z26im`. Direct WebKit passed the IFCZIP and draft case and seven assertions in `20261227T081358573Z-97848-uf2ij0`.

## Proof build r53

The selected occurrence can rotate about its parent-local Z. Its global identity and location stay fixed. Shared directions and axes are copied where needed, while another rotation can reuse the privately owned definitions. History restores the original IFC exactly.

- Frozen build `20261227T081428735Z-99532-iogmki` and strict TypeScript `20261227T081513461Z-1761-iyy2e6`. The frozen Chromium and markup suite passed 45 cases and 447 assertions in `20261227T081513463Z-1763-xpsvii`. The large viewport, German accessibility and WebKit IFCZIP draft cases passed in `20261227T081758741Z-6419-mlmt0p`, `20261227T081513461Z-1762-yvf1d7` and `20261227T081758740Z-6420-5zhfrk`.
- Independent WebIFC verified the actual browser export and measured a 90° turn across all 34 wall vertices while retaining product #16 and placement #9 (`20261227T081457366Z-1389-5o4745)).
- Staged `20261227T081922248Z-8390-1tanka`. All eight files match the frozen candidate and total 6,100,598 bytes. Inventory SHA-256 `3cdf1c6898a147bdd510f60a285cdd50cd290a0cf3d71c864751d63bf96aa965` verified in `20261227T081956535Z-9184-yb8yqm`. The installed checkout passed the rotation case and six assertions in `20261227T081956645Z-9182-afalpf`.

## Proof build r54

The viewport reuses per-mesh bounds to skip projection, sorting and raster work for geometry located entirely outside the viewport. The frame keeps a margin for visible triangle outlines. An independent Three.js projection checks the boundary and far-origin cases. Chromium verified that an offscreen pan submits zero demo-wall faces and Fit restores all 12.

- Frozen build `20261227T081910726Z-8108-482b0c`, strict TypeScript `20261227T081910726Z-8107-j96ex2`, and the focused rendering/Three suite `20261227T081956442Z-9183-014adn`. The baseline submitted 12 offscreen fill operations (`20261227T081826877Z-7122-o0o4sk)).
- Frozen tests passed 47 cases and 478 assertions in `20261227T082100378Z-10649-dxsmu6`. The 129,792-triangle viewport and direct selection case passed in `20261227T082213880Z-12449-f0tok1`. Mobile axe and WebKit round trip passed in `20261227T082100378Z-10650-q95xmf` and `20261227T082100378Z-10648-koxgfc`.
- Staged `20261227T082322672Z-14028-6hqk12`. Eight files totaling 6,101,281 bytes match the candidate. Inventory SHA-256 `4dfb746614cfe8e1fd7f2720e7a9a7827abb637e718b3d4597877b6f7fe12ee8` was verified in `20261227T082431079Z-15422-5whw7d`. The installed culling and rotation cases passed nine assertions in `20261227T082446089Z-15729-aykohn`.

## Proof build r57

The editor duplicates an independently editable wall into the same IFC storey, preserves the active search, and supports platform undo and redo shortcuts outside editable form controls. The duplicate keeps its own shape and placement. See [the duplication evidence](./ifc4x3-duplicate-wall.md).

- Frozen build `20261227T082619142Z-17650-24dpn2`, strict TypeScript `20261227T082619523Z-17669-iaq0i8` and 49 Chromium cases with 490 assertions `20261227T082619534Z-17668-ohaqmr`. Mobile axe, WebKit and the 129,792-triangle viewport passed in `20261227T082619516Z-17670-kcbn6t`, `20261227T082915723Z-21995-2ko1da` and `20261227T082915529Z-21994-i70mvt`.
- Staged `20261227T082939474Z-22726-i7puxr`. Verified all eight files and 6,109,197 bytes in `20261227T083025435Z-23924-h33e0f` with inventory SHA-256 `1335180279c7f4fb0f8a155dd3ca9209357b745a0fb070095dcb4db37f0934e9`. Direct checkout duplication and keyboard tests passed 12 assertions in `20261227T083025455Z-23926-tpksvg`.

## Proof build r61

Local hidden-object controls and storey isolation retain the complete IFC. IFC4.3 document title edits preserve untouched source bytes. Narrowing a text query reuses prior matches until an edit changes the model. The instrumented test reduced the search from 3,072 objects to 64 and verified that renaming refreshes the results.

- Frozen build `20261227T083617090Z-32080-si3luq`, strict TypeScript `20261227T083617090Z-32081-qw611j` and 55 cases with 530 assertions `20261227T083815975Z-34680-s1nryt`. Mobile axe, WebKit and the large viewport passed in `20261227T083815964Z-34679-u1n573`, `20261227T083815975Z-34678-fsh9zs` and `20261227T083931822Z-36815-atteqj`.
- Staged `20261227T084205255Z-41113-lianii`. Verified all eight files and 6,112,447 bytes in `20261227T084220470Z-41547-mw0hg5` with inventory SHA-256 `4be24d1303212096122bbff6815328d5c9fa5ef5463ab0fe238283ee5d44a25e`. Direct checkout passed the source, search and isolation cases with 16 assertions in `20261227T084220462Z-41549-1ws1hb`.

## Proof build r63

The hierarchy now browses IFC4 and IFC2x3 spatial membership, selects occurrences, and follows renames and undo. IFC4.3 wall creation also works in an empty metre storey. The wall and its new spatial containment form one event and undo restores the exact prior file. WebIFC confirmed the authored relationships and independently interpreted both earlier-edition catalogs. See [the hierarchy evidence](./ifc-earlier-edition-hierarchy.md).

- Frozen build `20261227T084403544Z-44696-qdkf5z`, strict TypeScript `20261227T084403544Z-44695-9ieig3`, and 53 Chromium cases with 496 assertions `20261227T084450736Z-46063-lorf6k`. Earlier-edition worker replay and cancellation passed in `20261227T084004323Z-37720-nd9n6r`. The two independent WebIFC oracles passed in `20261227T084004321Z-37721-bjjcuz` and `20261227T084450739Z-46067-m8zhom`.
- Mobile axe, WebKit and the 129,792-triangle viewport passed in `20261227T084451543Z-46066-nwvsim`, `20261227T084450742Z-46068-1ixtxd` and `20261227T084450740Z-46064-4v6cpl`.
- Staged `20261227T084613216Z-49462-lj8lyr`. All eight installed files match the tested candidate and total 6,115,555 bytes. Inventory SHA-256 `7f7ecd06f08ae95a0c2b5299745f9e9f161789bba92b9ffd991d4007a71b5a36` was verified in `20261227T084625985Z-50591-5e24we`.

## Proof build r64

The IFC4.3 editor deletes an occurrence and updates its supported containment and property memberships in one history event. The action requires explicit confirmation, retains the active search, and replays after restoring a local draft. Known shared definitions are preserved. See [the deletion authority and independent WebIFC result](./ifc4x3-delete-occurrence.md).

- Frozen build `20261227T084554103Z-48241-o4l7yt`, strict TypeScript `20261227T084554114Z-48242-uu1dg0` and 54 Chromium cases with 510 assertions `20261227T084625985Z-50589-3z5od1`. Mobile axe, WebKit and the large viewport passed in `20261227T084625955Z-50588-9y9bbj`, `20261227T084626008Z-50592-e43z9r` and `20261227T084625955Z-50587-67wbf9`.
- Staged `20261227T084740934Z-54533-epnr23`. Verified all eight files and 6,119,978 bytes in `20261227T084752743Z-55384-n2s023` with inventory SHA-256 `2e74252fa7751e1b8e68319645724e50a81307cbf2d2c3f28ee6059af2de6c9b`. The two direct browser cases passed 18 assertions `20261227T084752745Z-55382-j1bvhy`.

## Proof build r66

The IFC4.3 occurrence inspector reads native quantity sets and updates independently owned, uncalculated values. It retains explicit units, lists formula-backed values and protects shared values. A localized decimal edit changes only the quantity's STEP number. The independent WebIFC oracle verifies the stored number, unit, formula and shared relationship.

- Frozen build `20261227T085101528Z-74070-uy878t`, strict TypeScript `20261227T085101530Z-74072-vjee9q`, 55 Chromium cases with 522 assertions `20261227T085123140Z-76402-4rmlz1` and independent WebIFC `20261227T085123224Z-76403-t0tvnv`. Mobile axe, WebKit and the 129,792-triangle viewport passed in `20261227T085123312Z-76401-ih9c33`, `20261227T085123179Z-76404-am7j1r` and `20261227T085123214Z-76405-yvkfrm`.
- Staged `20261227T085226181Z-83712-yktuev`. Verified all eight files and 6,158,116 bytes in `20261227T085234859Z-84897-ctrg5n` with inventory SHA-256 `afe745eb49d8f0cde32df11da118a3080b8c3fa7c4e2342092970908c0c866f3`. The two direct quantity and deletion cases passed 26 assertions in `20261227T085234418Z-84898-tyqiwp`.

## Proof build r68

IFC4 and IFC2x3 title and name edits now retain the exact surrounding STEP source, including BOM, CRLF and meaningful comments. IFC4.3 deletion retains external trivia, untouched number lexemes and neighboring records. Undo can restore a nonrenderable native occurrence, which the prior preview gate wrongly treated like newly authored geometry. The stronger viewport requirement still applies when a new wall is authored or redone. See [retained earlier-edition source](./ifc-earlier-edition-byte-preserving-edits.md).

- Frozen build `20261227T085506390Z-8024-6oc0pp`, strict TypeScript `20261227T085505927Z-8023-71zxnk`, and 58 cases with 545 assertions `20261227T085601502Z-16267-kbogko`. IFC4.3 deletion semantics independently passed WebIFC `20261227T085601245Z-16265-2eh04d`. Earlier-edition source and cancellation passed 4 worker cases `20261227T085518534Z-9786-ktcj1d`, with WebIFC semantic verification `20261227T085148020Z-79105-52tmv7`.
- Mobile axe, WebKit and the large viewport passed in `20261227T085601247Z-16264-mjr95j`, `20261227T085601482Z-16266-n7awlj` and `20261227T085601516Z-16269-aazpew`.
- Staged `20261227T085710105Z-26761-mfihd9`. All eight installed files match the tested candidate and total 6,159,607 bytes. Inventory SHA-256 `a3366a76cc22596f944ab9f44cd6cfb03f3fdd8241154c1a37b8f702dcd88e1a` verified in `20261227T085717076Z-27862-i85lth`. The real Pages checkout passed five direct cases with 54 assertions `20261227T085717083Z-27861-8az6kg`.

## Proof build r75

The desktop geometry and inspector now sit side by side, with a compact mobile workspace verified down to 320 CSS pixels. The viewport can switch between shaded and wireframe modes while retaining native picking. Wall authoring and editing append native records while preserving the original BOM, line endings, comments and unchanged entities. See [the layout and raster verification](./ifc-viewport-layout.md).

- Frozen build `20261227T090717911Z-92954-3rh9ul`, strict TypeScript `20261227T090717912Z-92955-4k4ryv` and 62 Chromium cases with 587 assertions, including the 129,792-triangle viewport, `20261227T090849052Z-97688-6q62j4`. German mobile axe and WebKit passed in `20261227T090725516Z-93370-1c2tiz` and `20261227T090748746Z-94558-11fc4c`. Independent WebIFC validated exact author/property/duplicate outputs `20261227T090912170Z-98334-wqjvuj`.
- Staged `20261228T010444347Z-6866-mlwt6g`. All eight installed files match the tested candidate and total 6,171,822 bytes. Inventory SHA-256 `0ab0d28010a0d1e5ee8b04a64edd691d87bd9ded4abb7ef88ab06dd3546da382` verified in `20261228T010531323Z-8508-7mptwl`. Direct checkout browser verification is in `20261228T010531365Z-8509-1v5lur`. No commit or push.

## Proof build r76

The viewport retains validated geometry projection and painter ordering when only selection or a measurement overlay changes. It prepares a new projection for camera movement, model geometry, viewport size or section changes. The browser test recorded six depth sorts on the previous build and zero on this build for the same six selection changes. Orbit created one new depth sort and native picking remained valid.

- Frozen build `20261228T010755616Z-12863-9g3a3q`, strict TypeScript `20261228T010755609Z-12862-si73ho`, full Chromium regression 63 cases and 598 assertions `20261228T010849551Z-14437-1elv7t`, and German mobile axe `20261228T011057003Z-17599-fput5j`. Independent WebIFC confirmed native viewport geometry and appended IFC custody `20261228T010902715Z-14965-2yvw5w`. The current WebKit process failed at launch with a host bus error on two runs before loading the editor (`20261228T010926715Z-15907-1u5hz6`, `20261228T011016710Z-16899-qw7xav`). The previous revision passed the same workflow.
- Staged `20261228T011112009Z-17816-gnjrim`. Verified all eight files and 6,172,292 bytes with inventory SHA-256 `21cd89d126add3145a6e2d0d19c2036052de2cacae93bacd1516f00b8151289d` in `20261228T011122364Z-17999-57ecuz`. Direct browser verification passed two cases and 19 assertions `20261228T011122384Z-18001-n8dlc2`.

## Proof build r77

Fit selection frames the selected occurrence while keeping the rest of the model available. It retains the current view direction, respects hidden and sectioned geometry and leaves the original IFC bytes untouched. The viewport combines bounds for all representations of the occurrence. Independent Three.js checks cover orthographic and oblique views at local and survey coordinates.

- Frozen build `20261228T011355926Z-31402-xl2dzy`, strict TypeScript `20261228T011355932Z-31400-grp7yo`, 65 regression cases with 623 assertions `20261228T011414134Z-32630-ka3zo6`. The two independent projection cases passed 44 assertions `20261228T011355926Z-31401-geg8q8`. Mobile German axe passed `20261228T011529580Z-36661-5cmyyh`.
- Staged `20261228T011549612Z-37227-vl8c9d`. All eight installed files match the tested candidate and total 6,173,843 bytes. Inventory SHA-256 `a1ed4f6a3b06389d8319bd549c9377bf0d0d1b4aba461fe94ac1ac82acd83f63` verified in `20261228T011559124Z-37426-msmzdv`. The checkout passed the direct focus and responsive-layout tests `20261228T011559127Z-37428-292t2z`.
- The current WebKit executable crashed before navigation under both Bun and Node. The Node reproduction is `20261228T011518003Z-36433-u1tkwn`. macOS reported `SIGBUS` inside the remote inspector pipe initialization in `20261228T011449835Z-35315-pc08uq`. Revision r75 retains the last green WebKit workflow receipt.

## Proof build r82

The selected IFC occurrence inspector browses direct and inherited material relationships, preserving occurrence, type, association and layer identities. The wall fixture shows ordered layers, their millimetre thicknesses and the unset air-layer material. The quantity inspector distinguishes recorded material and unit provenance, including explicit metre and project-derived cubic millimetre displays. Original IFC export remains exact during inspection. See [the material scope and fixtures](./ifc-material-browsing-audit.md) and [the independent material checks](./ifc-material-inspection-verification.md).

- Frozen build `20261228T012501426Z-48878-qk425i`, strict TypeScript `20261228T012501426Z-48879-05a7zl`, 66 cases with 639 assertions `20261228T012507637Z-49114-p3xin6`. German mobile axe with the material panel open passed `20261228T012507627Z-49113-745nti`. WebIFC independently verified the native quantity edits and declared project units `20261228T011945169Z-41764-xio0bb`.
- Staged `20261228T012621337Z-51543-53tmz2`. Verified all eight files and 6,186,677 bytes with inventory SHA-256 `7a9be9770e4773e7131f66852d0d33d1976b52baa8b201c2610d64fe4afffa8c` in `20261228T012628532Z-51727-o74kgr`. The two exact checkout browser cases passed 28 assertions `20261228T012628556Z-51726-z68vtk`.

## Proof build r84

An unassigned IFC4.3 occurrence can create a named native material or link to a material already in the document. The edit creates the native association and joins undo and redo in one event. The viewport retains its current geometry. Independent WebIFC verified that two walls reference the same material through their respective associations. See [the material transaction evidence](./ifc-material-inspection-verification.md).

- Frozen build `20261228T012941147Z-56724-kj9zhf`, strict TypeScript `20261228T012941146Z-56725-77y6uv`, and 68 cases with 651 assertions `20261228T013015355Z-57776-4dx576`. German mobile axe passed with the assignment form and material browser open `20261228T013015355Z-57777-xu7huj`.
- Staged `20261228T013153657Z-60980-fw54uz`. All eight installed files match the tested candidate and total 6,194,569 bytes. Inventory SHA-256 `f19e491f038ac12fbf97c32104c5c5fb12fbf61f45844cb09cbf4daad5ace0eb` verified in `20261228T013214310Z-61490-rr5muo`. Direct checkout browser inspection and both assignment cases passed 27 assertions `20261228T013214318Z-61491-uz8548`.

## Proof build r85

The IFC4.3 authoring form creates rectangular slabs and columns as well as walls. Each solid uses the selected storey's local placement and containment, with dimensions retained when switching tools. The browser selects newly created occurrences and replays their native IFC records through undo and redo. An independent WebIFC parse of the browser-exported file verified both native classes and their geometry.

- Frozen build `20261228T013345735Z-63893-ebejqe`, strict TypeScript `20261228T013345717Z-63892-gw15zt`, and 69 regression cases with 670 assertions `20261228T013435068Z-65346-n4onno`. Independent browser-export WebIFC `20261228T013411946Z-64672-nnh88l` and German mobile accessibility `20261228T013435055Z-65345-1jktgy` passed. See [the prism authoring checks](./ifc-prism-authoring-verification.md).
- Staged `20261228T013548099Z-67649-674bvz`. All eight installed files match the tested candidate and total 6,196,649 bytes. Inventory SHA-256 `45e9bcf6ae96112f252afda255136b3cd21e855fc04fe0fdb7423f60bb9727ff` verified in `20261228T013759331Z-71596-d2ao3a`. Three direct checkout tests passed 31 assertions `20261228T013748356Z-71253-pl42yn`.

The reusable browser release sweep ran directly against the installed Pages checkout and passed all 69 cases and 670 assertions across 55 files in `20261228T013759343Z-71595-opab9t`. Its input list and runner are [ifc-browser-suite.json](./ifc-browser-suite.json) and [ifc-browser-release-sweep.ts](./ifc-browser-release-sweep.ts).

The later rotated-storey case validated an elevated 90° placement, unchanged bytes after undo, byte-exact redo and reopen, and atomic refusal for an invalid placement. Its final browser run passed nine assertions against the staged checkout in `20261228T014748794Z-2229-gvqzup`. WebIFC independently verified containment, world bounds and volume in `20261228T014759546Z-2506-a1yuhr`. This case is now in the browser release sweep. See [the rotated-storey report](./ifc-prism-rotated-storey-verification.md).

## Proof build r87

Walls, slabs and columns can now be inserted into an explicit IFC4.3 storey. The destination control presents eligible storeys by Name and STEP identity. It requires a choice when several targets are present. The form remains in metres and the insertion transaction resolves and writes the document's declared physical length unit. The original source and unrelated containment remain exact through the edit. WebIFC independently verified the browser-exported millimetre values, metre-space geometry and original and new containment.

- Frozen build `20261228T015324760Z-23670-lwqi4d`, strict TypeScript for the unchanged application and domain code `20261228T015136362Z-19690-6gpieh`, 71 cases with 690 assertions `20261228T015415028Z-24894-13ywhu`. Focused domain evidence is in [the multistorey contract](./ifc-multistorey-units-contract.md).
- Browser-export WebIFC `20261228T015415017Z-24895-9uzu1y` and German mobile accessibility at 390 px `20261228T015431429Z-25384-czugqv` passed. The authoritative source still has open guards around a malformed placement or existing containment. In the interactive path, a failed preview rolls back publication.
- Staged `20261228T015536716Z-27087-1hlev6`. All eight installed files match the tested candidate and total 6,205,953 bytes. Inventory SHA-256 `21092197b3f7ec26224c148c5839d22bf9f3614172e6b49b34f1508c40747828` verified in `20261228T015536803Z-27097-2m5wb2`. Two direct checkout browser cases passed 20 assertions `20261228T015536812Z-27098-7i1yh9`.

## Proof build r88

The editor excludes destination storeys with an invalid placement chain or malformed existing containment before offering authoring. Validation follows actual source references and the shared IFC geometry placement evaluator. In the browser, an invalid orientation hides authoring and the imported source remains byte-for-byte exportable. Valid rotated frames and multistorey millimetre projects continue to support insertion and exact history.

- Frozen build `20261228T015822520Z-30554-m39lmo`, strict TypeScript `20261228T015822527Z-30555-z0k8f0`, 71 cases with 692 assertions `20261228T015828402Z-30666-okns9m`. Focused domain regression passed 32 cases with 211 assertions, including 19 adversarial vectors, in `20261228T015817396Z-30453-9a72cz`. See [the adversarial audit](./ifc-multistorey-adversarial-audit.md).
- German mobile axe passed `20261228T015828399Z-30667-anck8v`. The two direct checkout cases passed 22 assertions `20261228T015959169Z-33066-y0qfml`. WebIFC verified millimetre values, world geometry and retained containment in the actual checkout export `20261228T020016137Z-33322-9cvpux`.
- Staged `20261228T015959038Z-33060-s6z0fi`. All eight installed files match the tested candidate and total 6,206,545 bytes. Inventory SHA-256 `e23ed8049cabb89d7e7eb5059972fc8fedda9b20f88c59d6d2c7c5506781e211` verified in `20261228T015959166Z-33065-kn0zy4`.

An additional exact checkout case authored into a storey whose placement is five metres above the source origin in a millimetre project. The browser case passed 11 assertions in `20261228T020256061Z-37283-cb506c`. WebIFC verified native dimensions and world-space bounds with the new bottom at 5 m and top at 8 m in `20261228T020302396Z-37468-361gjy`.
