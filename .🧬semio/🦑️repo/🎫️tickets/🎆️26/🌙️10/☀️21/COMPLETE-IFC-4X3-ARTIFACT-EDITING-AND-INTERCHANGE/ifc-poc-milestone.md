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

## Proof build r89

The standalone Pages checkout now creates rectangular native wall openings inside a supported wall or starting at its floor. The canvas shows the cut while retaining the host wall selection. The IFC export contains `IFCOPENINGELEMENT` and `IFCRELVOIDSELEMENT`. An unsupported cut leaves the original IFC bytes untouched, and undo restores them exactly.

- This standalone preview was built through the normal bundler with guarded, ticket-local source overlays while the managed component source graph was frozen. The opening source changes are reproducible through [the shadow builder](./ifc-wall-opening-shadow.ts), [the core patch](./ifc-wall-opening-candidate.patch) and [the UI patch](./ifc-wall-opening-ui-patch.json). Their live source integration awaits the native cut.
- Frozen bundle `20261228T022354143Z-67064-80fjri`, strict TypeScript `20261228T022354244Z-67065-6ynqjt`, 71 general regression cases with 693 assertions `20261228T022629799Z-70894-d407q9`, focused opening browser case `20261228T022355619Z-67109-byaefa`, and German mobile accessibility at 390 px `20261228T022629799Z-70893-h9dku0`.
- Staged `20261228T022800433Z-73329-5rebcz`. All eight installed files match the tested candidate and total 6,217,236 bytes. Inventory SHA-256 `338aae484fa7e29fd062af09222433259b5f6dfd24a79c8d4b1a7cefa63f1ea9` verified in `20261228T022801775Z-73354-j76m9d`. Direct checkout browser tests passed 20 assertions `20261228T022801776Z-73355-s8wuk7`.
- Independent WebIFC confirmed both checkout exports hosted by wall #16, with wall volumes of approximately 2.2 m³ for the internal opening and 1.98 m³ for the floor opening (`20261228T022813964Z-73618-kkefb0`, `20261228T022813951Z-73617-wqkvq4`). Opening authoring has one active through-cut per supported wall. Existing source with multiple through-cuts has independent geometry evidence in [the two-opening audit](./ifc-wall-two-openings-audit.md).

## Proof build r90

The standalone editor can remove an unfilled wall opening independently of undo. The operation removes the opening and its sole void relationship, keeps the host selected and preserves its other IFC records and containment byte-for-byte. The preview restores the solid wall. Source with a filling relationship, foreign ownership or an unexpected inbound reference refuses the removal.

- Reproducible overlay candidate `20261228T023206431Z-77660-o8cggv`, strict TypeScript `20261228T023206434Z-77661-ebfcev`, 71 general regression cases and 693 assertions `20261228T023242246Z-78397-k424p4`. Domain removal passed four cases with 68 assertions, including mid-scan cancellation and BOM/CRLF preservation, in `20261228T023308300Z-79111-mi8lxw`. German mobile axe passed `20261228T023242212Z-78396-n5dz52`.
- Staged `20261228T023405016Z-80482-ivnrrc`. All eight installed files matched the tested candidate and total 6,219,205 bytes. Inventory SHA-256 `1ed8eebc455b91090aac4ab252c8a06405e4311c88610ddb51dffed52ea9c51a` verified in `20261228T023406162Z-80496-x5ddgj`. The two direct checkout opening cases passed 13 assertions `20261228T023406124Z-80497-hvwodo`.
- WebIFC independently verified both created openings and the removal in actual checkout exports (`20261228T023434992Z-80968-fqb7uk`, `20261228T023434817Z-80967-ebhyvv`, `20261228T023434986Z-80966-ie6p9o`). The removal export retains the wall and containment, has neither the opening nor its void relation, and renders 12 triangles enclosing approximately 2.4 m³.
- Source integration is queued behind the managed native cut. Reproduce the exact preview through [the shadow builder](./ifc-wall-opening-shadow.ts) with the `--removal` option and [the removal scope](./ifc-wall-opening-removal-scope.md). The managed Rust/WASM component has its own compile and browser gates.

## Proof build r91

The standalone editor can create separate through-openings in one supported rectangular wall, including a door cut at floor level and a separate window. It refuses overlapping, touching or geometrically ambiguous cutters before committing. Each accepted cut is a separate native IFC history edit. The proof preview supports removing either unfilled cut through the existing guarded removal flow.

- Reproducible overlay candidate `20261228T024259591Z-90393-jec6r7`, strict TypeScript `20261228T024259579Z-90392-jg874n`, 71 general regression cases with 693 assertions `20261228T024427224Z-92085-am7qjj`, German mobile accessibility at 390 px `20261228T024427224Z-92084-hnw4ct`. The focused producer suite passed 15 cases with 63 assertions, including the preview's bounded opening roster, in `20261228T024427231Z-92083-10t9w5`. See [the producer audit](./ifc-wall-multi-opening-audit.md).
- Staged `20261228T024550456Z-94141-osl7ko`. All eight installed files matched the tested candidate and total 6,222,464 bytes. Inventory SHA-256 `66f570275e4b03540a976adb888f39dcab7d949480f3604a54ed20fa8710753f` verified in `20261228T024550568Z-94151-15ydh9`. Two direct checkout browser cases passed 14 assertions `20261228T024550589Z-94152-efhh28`.
- WebIFC independently verified the two expected host relations and relative placements, and measured approximately 1.93 m³ after both cuts in the real checkout export (`20261228T024608362Z-94564-irypbh)).
- The preview is reproducible with [the shadow builder](./ifc-wall-opening-shadow.ts) and its `--removal --multi` options. Opening changes are stored in the ticket overlays while the managed source cut remains frozen. The production Semio input bytes were not changed by staging the Pages preview.

The combined checkout journey also removed the door opening while retaining the window and independently verified undo and redo (15 assertions, `20261228T024723210Z-96219-060q48`). WebIFC measured approximately 2.35 m³ and 32 triangles in the resulting wall (`20261228T024749043Z-96768-d4ddrt`).

## Proof build r92

The standalone editor can replace an exclusive direct occurrence material with a new or existing bare IFC material. The association and its product keep their IDs. Both material records remain available. History replays exact STEP bytes and the viewport raster stays the same. Inherited, shared and structured material assignments remain inspectable.

- Candidate `20261228T025154328Z-2810-pksjx3` passed strict TypeScript (`20261228T025154346Z-2808-uaq65q`), 71 general regression cases with 693 assertions (`20261228T025403425Z-6774-vbefrg`), and the German 390 px keyboard and axe check for replacement (`20261228T025305454Z-4820-jhsfk2`). The Assign material tests now assert that Add is unavailable for an assigned item, while the separate focused case tests the new Replace action.
- Staged `20261228T025618758Z-10659-j3ul5t`. All eight installed files matched the tested candidate and total 6,225,139 bytes. Inventory SHA-256 `0ed31ca29df7c7ebbebe2dfc0b0f2f5db799f29c3e1bdc61a34902129b2f8c7f` verified in `20261228T025628971Z-10858-8a21nh`. The real checkout passed the material replacement case with 12 assertions (`20261228T025628955Z-10859-f07qsg`). WebIFC then read the export and confirmed that association #18 still belongs to wall #16, with new Timber material #19 and original Concrete #17 both present (`20261228T025655898Z-11741-6q531t`).
- [The shadow builder](./ifc-wall-opening-shadow.ts) uses `--removal --multi --material-reassign`. [The typed overlay report](./material-overlay-report.md) records the assignment preconditions. Production Semio files remain pinned for the managed Rust/WASM cut.

## Proof build r93

The standalone editor can remove an exclusive direct material assignment while retaining both products and the reusable material record. It refuses shared assignments and validates incoming references before removing the relationship. Browser checks cover exact IFC source preservation, unchanged viewport raster, and exact undo and redo.

- Candidate `20261228T025640731Z-11328-48cxjt` passed strict TypeScript (`20261228T025640777Z-11329-xz13sh`), 71 general regression cases with 693 assertions (`20261228T025655719Z-11743-szmf44`), the German 390 px keyboard and axe checks (`20261228T025718267Z-12430-fdlnij`), and two focused material cases with 21 assertions (`20261228T025655880Z-11742-uwna9n`).
- Staged `20261228T025820300Z-14555-iws8mq`. The exact eight installed assets total 6,226,668 bytes. Inventory SHA-256 `66cd6fff487eb1d9122bb5c58d98bf131428193ee5654c3a7a4bbd939837117f` verified in `20261228T025902571Z-15670-0gxzna`. The exact checkout removal journey passed nine assertions (`20261228T025902575Z-15668-a0kmwc`). WebIFC then read the checkout export and independently confirmed relationship #22 absent, walls #16 and #20 retained and material #21 preserved (`20261228T030058134Z-19281-zhupab`).
- Reproduce through [the shadow builder](./ifc-wall-opening-shadow.ts) with `--removal --multi --material-reassign --material-remove`. See [the removal scope](./material-removal-audit.md). The managed native producer retained its pinned production inputs.

## Proof build r94

The standalone editor can move and resize an existing unfilled rectangular through-opening in its host wall. The form reads the retained native geometry in metres. The edit retains the opening, host and void relation identities and preserves unrelated source rows. It refuses out-of-wall cuts, filled openings and shared geometry. A submission with unchanged values preserves history.

- Candidate `20261228T030042664Z-18753-n75w2f` passed strict TypeScript (`20261228T030042613Z-18754-pkolcl`), 71 general regression cases with 693 assertions (`20261228T030224532Z-21404-euaekd`), three earlier opening journeys with 28 assertions (`20261228T030135103Z-20285-zl2rf3`), and the German 390 px keyboard and axe checks (`20261228T030224564Z-21403-gszp8i`). Opening edit red–green is recorded in `20261228T030119105Z-19826-djynn4` and `20261228T030300129Z-22350-cubskl`.
- Staged `20261228T030403445Z-23983-s4szx0`. All eight installed files match the tested candidate and total 6,239,857 bytes. Inventory SHA-256 `2066ce00c87ff8c8804e224132134b2d6e2c7fa39437032f7530aa2fe756a975` verified in `20261228T030417315Z-24254-p5evh5`. The unmodified, invalid, valid, filled, undo and redo paths passed 23 assertions in the exact checkout (`20261228T030416941Z-24253-tel0re`). WebIFC then read the checkout export and confirmed host #21, opening #33 and relation #34, with 32 triangles enclosing approximately 2.10 m³ (`20261228T030442627Z-24830-0x70y9`).
- [The shadow builder](./ifc-wall-opening-shadow.ts) uses `--removal --multi --material-reassign --material-remove --opening-edit`. The r94 proof uses the earlier edit fragment. The shared admission refactor is being verified separately. Production Semio remains frozen during managed source inference.

## Proof build r95

Opening creation, inspection and resizing now share one IFC admission routine. An edit writes only the opening arguments that changed. Insertion skips the ownership scan. Edit and inspection scan nested references with bounded cancellation and reject unsafe dependencies, while allowing an edit at the supported 255-cut limit. The Pages controls and interchange behavior follow the r94 proof.

- Candidate `20261228T031144762Z-33603-p2pd3t` passed strict TypeScript (`20261228T031144514Z-33604-qz4q0v`), 71 general regression cases with 693 assertions (`20261228T031257939Z-35291-gyom9k`), 45 neutral producer cases with 165 assertions (`20261228T031108666Z-32792-li9wou`), four focused browser cases with 51 assertions (`20261228T031207287Z-34063-db9b0f`), and the German 390 px keyboard and axe checks (`20261228T031257943Z-35290-p5iduu`). See [the shared admission report](./ifc-wall-opening-shared-verification.md).
- Staged `20261228T031431656Z-38340-9y08d7`. All eight installed files match the tested candidate and total 6,233,512 bytes. Inventory SHA-256 `0f5b9dda84c826af8da3729e11ad6fc333f04c94d6e71ab519a20ad61b9ee172` verified in `20261228T031438458Z-38763-wih1no`. The real checkout repeated the opening edit and refusal workflow with 23 assertions (`20261228T031438501Z-38764-49g25i`). WebIFC confirmed the frozen candidate's browser export kept the expected 2.10 m³ volume and native identities (`20261228T031257953Z-35292-h2kolj`).
- [The shadow builder](./ifc-wall-opening-shadow.ts) uses `--removal --multi --material-reassign --material-remove --opening-edit --opening-shared`. Its read-only `--source-plan` emitted seven file preimages and expected postimages in `20261228T031222391Z-34481-mup2ek`. Production inputs remain frozen while the managed source graph retries.

WebIFC repeated the independent exact-checkout r95 export verification in `20261228T031534701Z-40165-3nvt01`, measuring 2.100000031 m³ from 32 triangles and reading the same three native identities.

### r95 normal source build

After the prior managed descriptor run terminated, the seven verified r95 source files were integrated in one guarded batch (`20261228T034539485Z-16463-i0sw35`). The normal Semio standalone build, without an overlay (`20261228T034546610Z-16593-ppf82y`), emitted byte-identical assets to the installed Pages checkout (`20261228T034547058Z-16599-d1x118`). Both inventories contain eight files and 6,233,512 bytes with SHA-256 `0f5b9dda84c826af8da3729e11ad6fc333f04c94d6e71ab519a20ad61b9ee172`. The r95 checkout was directly reproducible from the normal source tree.

## Proof build r100

The Pages editor creates native doors or glazed windows inside eligible wall openings and can remove these fillings without deleting the cut. The filling controls are keyboard-operable in English and German. The shared planner checks the captured source revision, validates the host’s existing storey and excludes stale edits before the preview can publish.

- The pinned runner rebuilt the candidate byte for byte before and after acceptance (`20261228T034954889Z-22230-5mgrvs`). It passed strict TypeScript, 71 general regression cases with 693 assertions, both filling workflows with 35 assertions, four WebIFC checks and the German 390 px accessibility workflow with bilingual validation states. Four additional opening workflows passed 51 assertions (`20261228T035442542Z-28081-vyv9sp`).
- Staged `20261228T035717658Z-31839-pzwu5r`. All eight installed files match the tested artifact and total 6,241,842 bytes. Inventory SHA-256 `a9a969e682c4237c7734b2a7606c0a4f4212102e048436f57701f19c048c90d6` verified in `20261228T035740440Z-32205-rwa4z3`. Both installed browser workflows repeated successfully (`20261228T035742751Z-32232-h8rqaj`, `20261228T035745859Z-32335-t0dkrb`). WebIFC confirmed the original wall and opening identities, a 0.05 m³ door, a 0.03 m³ window with transparent glazing and both removals (`20261228T035759927Z-32667-8x1h82`, `20261228T035759933Z-32670-sejzw2`, `20261228T035800044Z-32668-3znrex`, `20261228T035759934Z-32669-sfu0xz`). The host wall kept its approximately 2.20 m³ volume.
- The r100 Pages files were built from a frozen ticket overlay. Its four-file source integration plan was verified without changing the live source (`20261228T035700918Z-31485-vgrpqk`). The ordinary Semio source remains on the verified r95 code during the native build. No agent committed or pushed either checkout.

## Proof build r101

The Pages editor moves a supported rectangular opening and its attached door or window as one native edit. The inspector identifies which filling moves and enables only position inputs. It refuses placements that would exceed the host and leaves the saved file untouched after refusal. One edit changes only the opening’s point record; the wall, relationships and native filling placement stay the same. Preview, undo, redo and reopen follow the retained IFC bytes.

- The pinned runner `20261228T041229712Z-24067-gnd2os` rebuilt all eight candidate assets byte for byte before and after acceptance. It passed strict TypeScript, 71 general cases with 693 assertions, both filling creation and removal workflows with 35 assertions, and the movement journey with 17 assertions. WebIFC separately validated creation, removal and the window’s 1 m world displacement. The 390 px German keyboard and axe run `20261228T041649731Z-59805-u7bt2b` additionally opened the filled move form, verified which inputs remained enabled and checked the layout.
- Staged `20261228T041701067Z-60170-1b7flf`. The eight installed assets total 6,247,857 bytes and exactly match the tested digest `e8844990b9a6cee54f9b8afcb2bf288625410211130ad99023c4965991b59193` in `20261228T041707619Z-60377-r6q02h`. The actual checkout repeated the 17-assertion movement workflow in `20261228T041707624Z-60379-qo7r97`. WebIFC independently verified the same world displacement and native IDs in the installed export in `20261228T041722357Z-60781-1bvce8`.
- [The neutral producer report](./ifc-filled-opening-move-report.md) records independent door and window tests, shared-ownership refusal, millimetre unit conversion and a rotated elevated storey. The tracked release workflow uses [the pinned acceptance runner](./ifc-opening-fillings-acceptance.ts) with `--filled-opening-motion`.
- The live source transition is prepared, with digest `16ab647e77d06d7c224559cf44cc98dbec9f886ce237a3cf221e6cdc89e4ceed`. All four changes were verified in `20261228T041341932Z-39560-ingz1h`. The ordinary Semio source remains on r95 while the native producer prepares its source cut. The Pages checkout is available for the user's commit and push.

## Proof build r102

A supported door or window now exposes its panel thickness when the user selects the filling itself. The edit validates the thickness in metres against the retained opening depth. It changes one native rectangle profile argument and refreshes the geometry. The browser cases check refusal, no-op, viewport updates, exact history and reopening. The placement, wall, opening, relationships and window shading retain their native identities.

- Pinned acceptance `20261228T043336176Z-92305-fhhwaa` rebuilt all eight candidate assets byte for byte before and after the checks. Strict TypeScript passed, along with 71 general cases and 693 assertions, both added thickness journeys with 28 assertions, the earlier filling and movement workflows, and the 390 px bilingual keyboard and axe checks.
- Staged `20261228T043833459Z-2217-p01wdf`. The eight installed files total 6,253,975 bytes with exact inventory SHA-256 `84b0a429e5bfa073c852bb0505190490aab6ed1d61380a96c02180e000a2d5e5` verified in `20261228T043847340Z-2630-jw0mr1`. Both installed browser workflows repeated successfully (`20261228T043847337Z-2631-2cfe9e`, `20261228T043858183Z-2987-pppfjn`). WebIFC then read those installed exports and measured both final panels at approximately 0.18 × 1 × 1 m, confirming the source placement and relations in `20261228T043915765Z-3497-z91rgs`.
- [The domain report](./ifc-filling-thickness-report.md) records physical-unit compare-and-set and conservative ownership. The source activation plan `71e845a1f1e629e430a7f36214066e1b0cf58b63ca257ac6ed4eb93056c95655` was verified without changing live files in `20261228T043505519Z-95489-5bhiln`. The ordinary Semio source remains on r95 while the native producer owns its source freeze.

## Proof build r103

The editor now inspects native circular and rectangular slab openings in the official IFC4.3 exchange fixture. The read-only view shows the host and void relation, the source-declared opening type, placement relative to the slab and dimensions in metres. Opening inspection leaves the entire IFC byte-identical on export. The verified door/window thickness, filling and movement workflows are included.

- Pinned acceptance `20261228T043613436Z-97291-5xnn7x` rebuilt the eight assets byte for byte before and after testing. Strict TypeScript passed, along with 71 general cases and 693 assertions, both earlier filling workflows, and five slab domain tests plus the official browser workflow with 43 assertions between them. The 390 px English/German mobile and axe workflow passed. WebIFC confirmed the official source geometry, units, placements and void relationships. These checks cover source inspection independently of slab Boolean quality.
- Staged `20261228T044034870Z-5885-goue2p`. The installed eight assets match the tested digest `6fcce3a3432bfdcf189e4891672f2638b02a783f9ddc46629dea3d47d0f65bd1` and total 6,261,417 bytes, verified in `20261228T044041194Z-6022-myognf`. The installed official slab workflow repeated successfully with 25 assertions in `20261228T044041186Z-6021-fb0dyl`.
- [The slab integration report](./ifc-r103-slab-opening-integration.md) distinguishes the reported native profile dimensions from Boolean evidence. The verified source activation plan `af66d526c9a4a75cef727217823ab45dc3273223463808b339b7e0b299d4ba01` replaces four files and creates the inspector module. Neither it nor the newer filling changes have entered the managed native source cut yet.

## Proof build r104

Users can follow the native relationships from a slab to its openings and back. The editor keeps the active entity search when navigating, excludes ambiguous void relationships and pages large lists in groups of 32. The inspector’s unit work now indexes the relevant declared unit rows and bounds its queue to existing source rows.

- Exact acceptance `20261228T045220464Z-25143-bfgv2b` rebuilt the candidate byte for byte before and after the checks. Strict TypeScript passed, along with 71 general regression cases and 693 assertions, neutral unit parity, the independent WebIFC unit conversion oracle, official opening inspection, English/German navigation, pagination and the 390 px keyboard and axe checks.
- Staged `20261228T050909525Z-60577-i04vcf`. The installed eight files total 6,265,210 bytes with exact digest `652a0fea12ec7e987653d95d5d0fa22b8f9bccbdabc1f599811a3d956925498e` verified in `20261228T050917436Z-60846-p2uxon`. The installed English/German navigation and pagination repeated with 55 assertions in `20261228T050917436Z-60845-gbn6ur`. They preserved the exact IFC export.
- [The r104 integration report](./ifc-r104-slab-navigation-integration.md) records the focused evidence and source preimages. The ordinary Semio tree is still frozen at r95 for the managed build. The current stock Firefox attempt is queued in `20261228T050917445Z-60847-w65l6p`.

## Proof build R107

On 28 December at 06:12 UTC the Pages checkout `/Users/ueli/Documents/ifc.semio-tech.com` received its exact eight-payload standalone IFC build (6,295,066 bytes) plus `.ifc-poc.json`. SHA-256 `0c8d3c83f43c8f7c3ae2a311a70dce42b6641f336ea2584a183d51d7757d0ed2`. The bundle adds native multiple rectangular slab openings and selective removal with undo/redo, a repeatable cancelled slab inspector, and an English/German local draft chooser with retained historical revisions, conflict detection and separate-copy recovery. The complete aggregate of ten exact regression slices and seven release sections passed `20261228T061144052Z-95418-t6wjfd`, including 71 cases, 693 assertions, deterministic builds, strict TypeScript, live browser editing, pinned WebIFC oracle and mobile axe. Staged over exact R104 in `20261228T061223711Z-96512-u3zf94`, verified byte for byte in `20261228T061234230Z-96790-2bty37`; the nine files are untracked (`20261228T061234226Z-96792-ipv2uy`). Details in [the R107 report](ifc-r107-removal-and-draft-history.md). The user retains commit and push. The managed Rust/WASM release remains a separate active gate.

Installed Chromium passed the 320/390 px editor layout, real two-cut export and distinct-content local draft recovery (3 cases, 70 assertions; `20261228T061313507Z-97923-rs79uk`). Independent WebIFC read 2.0000000298 m³ and two distinct native cut relationships in the installed build export (`20261228T061347785Z-98999-5mhy82`). Installed Firefox 162.0.1 independently rendered, edited and exported the existing opening and confirmed exact STEP changes (`20261228T061234258Z-96789-f2iby3`).

## Proof build R108

The eight-payload standalone IFC build installed at 06:40 UTC on 28 December adds native top recess authoring and selective removal alongside other disjoint openings, with cancellable edits and a bilingual keyboard mode. The Pages checkout holds SHA-256 `4746f668bb5a625bafff065efe81bafca3ea58af96bd890286e7118a678433a7`, 6,300,233 bytes plus the inventory receipt. The complete aggregate of ten slices and eight release sections passed in `20261228T063948102Z-54005-939yrm`; the regular managed full release gate independently passed `20261228T062142504Z-14246-dlreq2`, with 71 general cases and 693 assertions. The authenticated stage `20261228T064001253Z-54530-rv39tn` replaced the exact R107 inventory. Installed byte verification `20261228T064016643Z-55177-zooie8`, Chromium `20261228T064033426Z-55712-3ohi8t`, and WebIFC `20261228T064047860Z-56155-wmtdif` passed. The nine deliverable files are untracked (`20261228T064047859Z-56154-pj4qch`). The installed Firefox request is `20261228T064016651Z-55173-t3w6iv`; R107 previously passed on Firefox 162.0.1. Detailed evidence is in [the R108 report](ifc-r108-recess-integration.md).

## Proof build R110

At 06:57 UTC on 28 December the Pages checkout received the responsive viewport and localized import-progress build. The eight payload files total 6,300,414 bytes and match inventory SHA-256 `e50a8b7de1ab52044ddce98ddff3d893b08a9a299618c1fa6c967b06f19dbc4a`. All 71 browser regression cases and 693 assertions completed across ten slices, with eight focused sections including deterministic compilation, strict types, mobile axe, localized import phases, and native recess export validated with WebIFC (`20261228T065721979Z-90214-v6wf5u`). Authenticated stage `20261228T065739778Z-90757-t2n6d4` replaced exact R108; independent installed byte comparison passed `20261228T065745921Z-90967-10bp9v`. See [the viewport performance report](ifc-large-viewport-continuations.md) for controlled comparisons and the next import experiment.

## Proof build R111

At 07:07 UTC on 28 December the checkout received the verified shared-tessellation build. It preserves all earlier editing controls and validates each placement while reusing successful authored closure checks within an import. On the 129,792-triangle test model one cold first-preview measurement fell from 9.25 to 1.95 seconds. Differential tests preserved exact reflected/nonuniform mapped geometry with authored normals, grant behavior and cancellation. The eight payload files total 6,300,461 bytes, SHA-256 `5b0b6e772b907714d40e9c1c8e7f140aa1e06c3469278a6fcbb374cbfc804a2e`. Exact 71-case/693-assertion and eight-section verification passed in `20261228T070654247Z-11106-jje13a`. The stage `20261228T070712800Z-11753-9ek8uq` and installed comparison `20261228T070720564Z-11989-bxpsdh` passed. See [the viewport performance report](ifc-large-viewport-continuations.md) for proof details.

## Proof build R112

The Pages checkout holds the native rectangular beam build, with keyboard creation, bilingual dimensions, storey placement controls, and reversible export. The independent WebIFC oracle validated the rotated-storey geometry in metres and millimetres. The eight payload files total 6,303,686 bytes, SHA-256 `cc3ee04f56c81f5256d041699d172428ca5d2eb5eacc35384638beabec005ce9`. The 71-case/693-assertion and eight-section release gate passed `20261228T072106502Z-40782-8k1xpn`. The ordinary build from integrated source matched in `20261228T072122497Z-41404-e8fu63` and was staged `20261228T072154286Z-42368-xm2f8p`. The installed files matched in `20261228T072200849Z-42645-l83nuo`. See [the beam authoring report](ifc-beam-authoring-report.md).

## Proof build R114

Installed at 07:47 UTC on 28 December. The Pages build adds independent beam duplication and a single reversible length, width and height edit. Browser coverage includes localized numeric input retention, reopening the edited IFC and a mobile accessibility check. WebIFC confirmed the resized beam and an unchanged neighboring beam. Exact SHA-256 `0c86811267e5414e359e85a4016e2f404e370bc9fd5a65d9fe96177b2cb14aa2`, 6,310,626 bytes across eight payload files. Full acceptance `20261228T074655981Z-96861-132c5q` passed 71 general cases, 693 assertions and eight focused sections. Stage `20261228T074732958Z-98131-7doq3l`; installed byte proof `20261228T074739242Z-98362-lwmb47`. The user retains commit and push. See [the beam section report](ifc-beam-section-core-report.md) and [the managed release integration audit](ifc-release-ui-integration-audit.md).

## Proof build R115

The Pages checkout holds the verified GlobalId-search build, manifest SHA-256 `c05c89347577690d28d7ee4c3529e5acf9c110839863d589ac9ba021ac0d5a75`. All 71 regression cases and the eight acceptance sections passed, and the staged payload matched the verified candidate byte for byte. The maintained [GlobalId search report](ifc-r115-global-id-search-report.md) covers IFC2X3, IFC4 and IFC4.3 interchange, paging, history, and both frozen source application plans.

## Proof build R116

The Pages checkout holds the verified GlobalId inspector build and clipboard-denial fallback, manifest SHA-256 `ff0ee41a9c9f6b7637f8274b1fa1883e03f4e669aadb4a649644ea2de8a06b48`. All 71 regression cases and eight acceptance sections passed. Stock Firefox verified the installed inspector, native preview edits and STEP export. [Build and verification report](ifc-r116-global-id-inspector-report.md)

## Proof build R117

The Pages checkout holds guarded native IFC4.3 column section and height editing. It applies the three dimensions in one history gesture for the admitted upright private shape and explains when section sizing is unavailable. The exact inventory `dfa64d86b3982a57528dd4636ecda48a4aa565c2a8a51e48b259f3ee400815fb` passed all 71 general regression cases and eight focused sections. The staged eight-file payload matched the verified candidate byte for byte. [Column release report](ifc-r117-column-section-report.md)

Independent review found an uncovered malformed-placement case. R117 publication was withdrawn and the prior R116 checkout was byte-verified in `20261228T090337682Z-55745-t4eb6l` while the column admission is corrected.

## Proof build R119

The Pages checkout holds corrected native IFC4.3 column sizing, including arbitrary admitted horizontal yaw and refusal of orphan placement directions. The normal repository build emitted the exact verified eight-file inventory `3f097418dd4fb3b135608e129a908dbcdd223b239dc2868b8ce50e4df92b4f6c`, which passed all 71 general regression cases and eight acceptance sections and matched the staged checkout byte for byte. [Release and source report](ifc-r119-axis-pair-report.md)

## Proof build R121

The Pages checkout holds guarded native resizing for private upright rectangular columns with a simple direct material assignment. Independent WebIFC confirmed the material relationship and volumes after export. The exact eight-file inventory `eb3c663d3075fa8c27c8f3f99ba447cff31106ed6860486bd1f137c464556911` passed all 71 general regression tests and eight focused acceptance sections and matched the installed checkout byte for byte. [Release report](ifc-r121-column-material-unique-report.md)

## Proof build R122

The Pages checkout holds a common column admission guard for section and depth edits. Chromium verified that a conflicting material relationship refuses geometry changes and leaves the original IFC export intact. The exact build passed 71 general regressions and eight focused sections, and all eight installed payloads matched the candidate byte for byte. [Release evidence and next geometry gate](ifc-r122-column-depth-guard-report.md)

## Proof build R124

The Pages checkout holds native private column duplication and validates the resulting rectangular column preview before changing IFC history. It preserves the exact original STEP download when width or placement makes the result unrepresentable. The exact build passed 71 general regressions and eight focused sections and matched all eight installed files byte for byte. [Release report](ifc-r124-finite-column-preview-report.md)

## Proof build R125

The Pages checkout now checks rectangular previews before publishing beam and column edits and duplication. Collapsed geometry preserves STEP bytes and undo history. The exact build passed 71 regression tests and eight focused sections and matched all eight installed files byte for byte. [Release report](ifc-r125-beam-preview-report.md)

## Proof build R126

The Pages checkout now duplicates a private rectangular column with a supported direct material assignment. Its new private geometry and singleton material relation enter one native history edit. Original and copied columns retain independent section controls and the same unchanged material. The exact build passed 71 regression tests and eight focused sections and matched all eight installed files byte for byte. [Release report](ifc-column-duplicate-material-acceptance.md)

## Proof build R127

The Pages checkout now duplicates private rectangular beams and columns with a supported direct material assignment. The copy has separate geometry and a separate singleton relationship to the same material. Chromium and independent WebIFC verified native exports, and the 71 general regression tests and eight focused sections passed for the exact installed bytes. [Release report](ifc-r127-beam-material-draft-report.md)

## Proof build R128

The Pages checkout now duplicates private uncut rectangular slabs. The copied slab gets private geometry and placement records, and unsupported cut or recessed source slabs are refused. Chromium and independent WebIFC verified native exports, and 71 general regression tests and eight focused sections authenticated the exact installed bytes. [Release report](ifc-slab-duplicate-feasibility.md)

## Proof build R129

The Pages checkout and ordinary prototype source now support one-step length, width and thickness edits for a proven uncut private rectangular slab. Cut, recessed and other unsupported slabs cannot enter history via the older extrusion-depth form. Two successive edits round-trip through undo and redo, and all 71 general regression tests and eight focused sections authenticated the installed build. [Release report](ifc-slab-dimensions-report.md)

## Proof build R130

The tested and staged R130 standalone inventory is `bb692588ae280586dc2ad6c4e937afc4fb4239c9d201488e83f8da381f8b9410`, eight files and 6,328,840 bytes. Fit view and canvas Home restore framing at the current orbit. The wall inspector edits length, thickness and height when the authored rectangular body has private geometry, an upright sweep, aligned inner axes and unambiguous containment. Unsupported wall representations retain their existing safe controls.

Chromium reproduced the earlier orbit reset on R129, then passed Fit and Home in wide and tall viewports on the aligned R130 candidate. It also checked the new wall editor in English and German, including two separate transactions, byte-exact history, and refusal of the new controls on an opened wall. The pinned WebIFC 0.0.81 oracle confirmed the two changed STEP rows and geometry. Strict TypeScript and the focused core passed `20261228T113132431Z-98858-y3x81h`. The aggregate authenticated 71 browser regression tests, 693 assertions and eight focused sections in `20261228T113627411Z-30604-sl57km`.

Pages installation completed `20261228T113632707Z-31380-hnpcrm` and independently matched all eight assets and the manifest in `20261228T113637483Z-32022-4ozewv`. The exact four-file ordinary source plan was applied `20261228T113656417Z-34833-xnv0zz`. The normal build reproduced the same checkout in `20261228T113703412Z-35855-eyna0t` and `20261228T113707364Z-36476-qcc1we`. The seven live wall and Fit source tests passed 52 assertions (`20261228T113901315Z-53262-nn50ec`), and the combined source verifier recognized the full installed R130 generation (`20261228T113901315Z-53261-er0goi`).

[Wall dimensions and scope](./ifc-wall-dimensions-feasibility.md) · [Fit regression](./ifc-r129-fit-report.md) · [Publication preflight](./ifc-github-pages-publication-preflight.md)

Stock Firefox 162.0.1 passed the exact installed R130 with its isolated verified profile in `20261228T114010470Z-63491-1sfo9h`. For the authored wall #21, the browser changed only #17 and #18, confirmed dimensions 4 × 5 × 0.3 m in height × length × thickness order and restored the original and new bytes on undo and redo. Export SHA-256 `dc6d81d1cc97051915e07673fc9e3f1ee3f5ffcdf637deefdfffab6a8f837dea`. The same run exercised slab dimension history, numerical column refusal, GlobalId inspection, slab recess and wall opening.

## Proof build R131

R131 is staged in the Pages checkout. The exact manifest is `a0591958d66939dfccbd295ed1d6d1089d4cdc6438d9c9990cca8d8c31c6350e`, eight files and 6,330,175 bytes. The file trigger uses the app's selected language and retains the native chooser. Geometry inspection now reveals the entire dimensions form when it fits, or the first field in a constrained inspector. Desktop scroll remains in the inspector and mobile reveal leaves the software keyboard alone. A later interaction or cancellation prevents automated focus or scrolling.

Focused Chromium checked actual scrollport intersections for all wall dimensions and Apply, constrained fallback, mobile, focus retention, cancellation, and native pointer/keyboard file selection (`20261228T115441370Z-47787-83l7wv`). The strict core `20261228T115552188Z-52029-dfohza` rebuilt the exact candidate and confirmed these workflows and file, viewport, geometry, history, and WebIFC checks. The aggregate verified 71 regression tests, 693 assertions, ten regression slices and eight focused sections in `20261228T120015612Z-66125-ny3rth`.

The Pages checkout was updated `20261228T120028459Z-66685-exh939` and independently verified byte by byte `20261228T120028536Z-66711-5ic4ys`. App and markup were applied from the exact two-file plan `fb07212db7a943b5d09a3d2c01fd62d0837322a0625cad58b3b240c18ea14a4c` in `20261228T120039070Z-67123-gmir8u`, with installed source hashes confirmed `20261228T120100486Z-68038-mlt8yz`. The unmodified normal build `20261228T120046990Z-67477-waehpq` matched all eight Pages files in `20261228T120047124Z-67504-vl7w9m`.

[Localized file trigger](./ifc-file-trigger-report.md) · [Geometry reveal](./ifc-geometry-reveal-report.md) · [Publication preflight](./ifc-github-pages-publication-preflight.md)

Stock Firefox 162.0.1 authenticated and passed exact installed R131 in `20261228T120843805Z-96666-7lwgq4`. It verified the English and German file labels and visually clipped native control, then opened the pinned IFC through that same native input. The run also passed wall and slab dimensions with exact undo and redo, numerical column refusal, GlobalId inspection, slab recess and wall opening. Actual native chooser activation by a pointer and keyboard is covered by the Chromium file trigger case.

## Proof build R132

The Pages checkout holds R132, with IFCZIP filenames decoded according to the ZIP UTF-8 flag: CP437 when clear and strict UTF-8 when set. Filename validation and local/central byte agreement remain in force. The installed eight-file inventory totals 6,330,644 bytes with manifest SHA-256 `c05d673d234f2a3c6b8a586e8e7a761750dbac89500157ba71933382cb90823a`. The fresh ordinary source build `20261228T133704018Z-38615-a1hu8s` reproduced the same pin in `20261228T133729978Z-38988-pdnkq7`. Pages stage `20261228T133716832Z-38768-2fapvh` and the independent byte audit `20261228T133729976Z-38987-io9h2g` passed.

Chromium passed 71 general regression cases, 693 assertions and eight focused sections in `20261228T133150938Z-13220-3h14jr`; the dedicated filename workflow passed 22 assertions in `20261228T132142625Z-18281-i6l6pp`. Twelve ZIP cases and 54 assertions passed `20261228T133150939Z-13219-dus7l0`. Stock Firefox 162.0.1 passed `20261228T133559026Z-31809-jl8kzx`, including opening, slab recess, case-sensitive GlobalId, English/German chooser, CP437 import and malformed archive refusal. The user retains commit and push; no remote publication is claimed. [Filename evidence](./ifc-zip-filename-report.md)

## Proof build R135

The Pages checkout holds exact standalone manifest `04ef49535d3e7e68611ccf2cb91dc39f949807320cb7b9771a643d222f891ed2`, eight files and 6,331,431 bytes. Two ordinary source builds produced identical files, and focused real-browser acceptances covered accented and malformed Unicode ZIP filenames, property-set rename and byte-exact history, a 390 px edit and undo, and one-record IFC4 and IFC2X3 Name edits. The German viewport, wall geometry and draft restore were verified against the immediately preceding R134 candidate. The latest candidate’s ordinary source passed strict TypeScript. Independent WebIFC and Python verified exported IFC and ZIP bytes.

Local stage `20261228T145519428Z-57433-iapd16` and independent installed byte audit `20261228T145526231Z-58794-7fwk1d` passed. The previous R132 checkout contents remain backed by their exact self-contained rollback and broader 71-case Chromium and stock Firefox receipts. R135’s full Chromium and stock Firefox release suites and the native mounted editor remain separate pending gates. The user retains commit and push. [R135 evidence](./ifc-r135-zip-name-release-report.md) · [Publication status](./ifc-github-pages-publication-preflight.md)

## Proof build R136

The local Pages checkout holds eight exact standalone assets, 6,337,390 bytes, with manifest SHA-256 `32f4a0439b5bcb70bc637463c6cfbfe3a1f7c936ed2ded75e50dafdfbf65b721`. This adds Description editing in IFC4 and IFC2X3 through their existing retained history and source-preserving export, checks the Part 21 encoded length before mutation, and localizes the IFCZIP diagnostics and the Description limit in English and German.

Focused browser checks covered same-record history, preserved IFC source on undo and local draft replay, exactly accepted and rejected encoded lengths, German ZIP refusal with model retention, and multiline Unicode Description. The independent WebIFC oracle validated exact Description values and every unaffected decoded record. Strict TypeScript and 30 unit tests passed. The ordinary source build reproduced the two independent test bundles, and Pages installation and byte verification passed. The user retains commit and push. [R136 evidence](./ifc-description-zip-combined-browser-report.md) · [Publication status](./ifc-github-pages-publication-preflight.md)

## Proof build R137

The local Pages checkout holds exact standalone manifest `6743c9019d02e690526c978b896a211fb797dc7ce76e0ce0eddb64eba46ad374`, eight files and 6,339,682 bytes. This adds setting and editing Object type for IFC4 and IFC2X3 where the edition catalog provides the eligible declaration. Real browser and WebIFC checks covered an IFC4 proxy, an IFC4 project, an IFC2X3 wall, exact Undo, preserved bytes on length refusal, an accepted 256-character IFC2X3 label, and omission of the field for a relationship whose schema lacks the declaration. Direct clearing remains disabled pending conditional EXPRESS validation.

The ordinary source build reproduced both independent browser candidates. Strict TypeScript and six ordinary-source owner/worker tests passed with 138 assertions. Staging and independent installed byte verification passed at 15:45 UTC. The user retains commit and push. The managed broad regression and native runtime remain separate gates. [R137 evidence](./ifc-earlier-object-type-candidate.md) · [Publication status](./ifc-github-pages-publication-preflight.md)

## Proof build R138

At 16:19 UTC on 28 December, R138 replaced R137 in the local Pages checkout. The ordinary source reproduced eight files and 6,338,923 bytes at SHA-256 `b65ade48180d58baea10d6d062bde5e720635e6294231a679b82374e427a65ac`. This release moves edition sniffing to a cancellable worker, displays typed localized header progress and failure reasons, and preserves platform-modified keyboard input on the viewport. The exact browser accepted all three long-comment editions, preserved the previous IFC after cancellation and refusal, and distinguished Alt+ArrowUp from plain orbit. After installation, a German IFC2X3 Name edit restored via draft and later undid to the exact original bytes. [Release evidence](./ifc-edition-probe-v2-browser.md)

## Proof build R139

At 16:38 UTC on 28 December, R139 replaced R138 in the local Pages checkout. The ordinary source reproduced eight files and 6,339,802 bytes at SHA-256 `35de2b359a19e48ce24905ba4603b9d158efe33cabed85d13364e0f0a1af8b57`. Full UTF-8 decoding for IFC4 and IFC2X3 now runs in the edition worker. Real browser imports preserved a live IFC after late encoding refusal and matched the original BOM, CRLF and comments after edits and Undo. The user retains commit and push. [Release evidence](./ifc-early-worker-utf8-r139-release.md)

## Proof build R140

The Pages checkout received R140 at 16:54 UTC on 28 December. Its eight payloads total 6,342,218 bytes and match manifest `a7fad282f8c57b72548f59037770f8b8de88f758f0f4dc5056353a2f931f4db0`. Source reconstruction, guarded staging, exact IFC4 and IFC2X3 Tag and Name exports, and the installed local draft restore with byte-exact Undo are recorded in [the R140 release report](./ifc-r140-tag-name-release.md).

## Proof build R141

The Pages checkout received R141 at 17:04 UTC on 28 December. Its eight payloads total 6,344,617 bytes and match manifest `7c90d0f7edfb50f509fdffb1f15b61b7c16068fb20f5407184f3e4d5cbe50350`. [The Long name release report](./ifc-earlier-long-name-report.md#browser-acceptance-and-pages-delivery) records the source reconstruction, guarded staging, both editions of spatial field editing and independent browser export evidence.

## Proof build R142

The Pages checkout received R142 at 17:10 UTC on 28 December. Its eight payloads total 6,344,895 bytes and match manifest `ddded9de3520d69476ecf454f66cde4cb163e5adf40a5a352aff4bd2a941690d`. [Language preference release evidence](./ifc-r142-chosen-language.md) records the first-visit selector and browser reload tests.

## Proof build R143

The Pages checkout received R143 at 17:12 UTC on 28 December. Its eight payloads total 6,352,698 bytes and match manifest `5b3954bb30a268c869293b1519de4693a1d5e93e67de9ebf80bef64e710a687d`. [Worker startup release evidence](./ifc-r143-worker-bootstrap-release.md) records the ordinary and fault-injected browser results, exact downloads and independent WebIFC checks.

## Proof build R144

The Pages checkout received R144 at 17:22 UTC on 28 December. Its eight payloads total 6,352,741 bytes and match manifest `2d7edd6219af9c08aaf994f0d40cd76cf84086e2b66aca9d06c3da3761115eaa`. [Project Long name release evidence](./ifc-r144-project-long-name-release.md) records real browser editing in both editions, exact STEP exports and independent WebIFC checks.

## Proof build R145

The Pages checkout received R145 at 17:30 UTC on 28 December. Its eight payloads total 6,353,145 bytes and match manifest `fdd956de7332f7bdcb0f0bb57950b12ed3cb0ff2311e310235870d51a5e19916`. [IFC4.3 Long name release evidence](./ifc-r145-long-name-release.md) records real browser editing and draft restore for project and storey records with exact independent interchange checks.

## Proof build R146

The Pages checkout received R146 at 17:38 UTC on 28 December. Its eight payloads total 6,353,014 bytes and match manifest `480f1443d158edd0f57c8979febed5eb7120c51fd1e33c00457e573da36d6c6c`. [Single-read import release evidence](./ifc-r146-single-source-worker-release.md) records stream count, UTF-8 refusal and exact interchange verification.

## Proof build R147

The Pages checkout received R147 at 17:52 UTC on 28 December. Its eight payloads total 6,361,857 bytes and match manifest `c7ceeeaf2c8f21e68ee77ec36616805bd7dc393c6b756b4a8f576fa2bce1c183`. [Calibrated measurement evidence](./ifc-r147-measurement-release.md) records metres in both earlier editions, refusal with unknown units or contexts, and byte-exact exports.

## Proof build R148

The Pages checkout received R148 at 18:02 UTC on 28 December. Its eight payloads total 6,363,421 bytes and match manifest `c3d1c08d66a820b8557c349f8fc31895fda89c6226cf51fd4f9d3986666146fa`. [Replacement guard evidence](./ifc-r148-replacement-release.md) records real browser protection of accepted edits, confirmation, and IndexedDB draft restoration.

## Proof build R149

The Pages checkout received R149 at 18:09 UTC on 28 December. Its eight payloads total 6,363,659 bytes and match manifest `4ccab9b70af79f5572b21fa082db913c5c8f3578e55cc751da6f5792147a4026`. [Lookup cleanup evidence](./ifc-r149-length-unit-retirement-release.md) records bounded work, paired measurements, and independent browser import and export.

## Proof build R150

The Pages checkout received R150 at 18:16 UTC on 28 December. Its eight payloads total 6,363,837 bytes and match manifest `e0358f9e71188a39489daa303de5e29c6a1083d8df7c4f8c5a291d4dc02c89cf`. [Browser reload evidence](./ifc-r150-unsaved-reload-release.md) records accepted edit protection and the clean reload after saving.

## Proof build R151

The Pages checkout received R151 at 18:20 UTC on 28 December. Its eight payloads total 6,365,878 bytes and match manifest `4bed6311062bc9e96f83c461d868360e0a5cec05609a1c98ca6d78275d1d46fb`. [Section fit evidence](./ifc-r151-section-focus-release.md) records the real keyboard tangent case, rendered tip and exact browser export.

## Proof build R152

The Pages checkout received R152 at 18:40 UTC on 28 December. Its eight payloads total 6,384,394 bytes and match manifest `a4fef1b2992823b91f654855f2827d4f26e0f5a859fd38db42666d92b307f12b`. [Recovery evidence](./ifc-r152-local-recovery-release.md) records real browser restoration in all three editions, a stale cross-tab refusal and exact exports.

## Proof build R153

The Pages checkout received R153 at 18:51 UTC on 28 December. Its eight payloads total 6,384,540 bytes and match manifest `fc06ea784897a70cb7657d8fa3e24a9529b247d16cf63c86d8e13f8c59e9bf83`. [Multi-context measurement evidence](./ifc-r153-context-measurement-release.md) records real metre measurements, mixed-frame refusal and exact browser exports.

## Proof build R154

The Pages checkout received R154 at 18:57 UTC on 28 December. Its eight payloads total 6,384,523 bytes and match manifest `6d006901d82e7f371ff50039b7126a02cf4d59deb7b89d45aca4d4f3feef9992`. [Isolation camera evidence](./ifc-r154-isolation-camera-release.md) records the three axis views, the calibrated IFC4 pick and the identical sample export.

## Proof build R155

The Pages checkout received R155 at 19:13 UTC on 28 December. Its eight payloads total 6,385,189 bytes and match manifest `e0e96b13cf727094037842bc7ec184ec0d4e926ec50e1c7194e9a3f61f3d2ca3`. [Measurement guidance evidence](./ifc-r155-measurement-notice-release.md) records the bilingual browser check and enabled control on a measurable model.

## Proof build R156

The Pages checkout received R156 at 19:26 UTC on 28 December. Its eight payloads total 6,385,308 bytes and match manifest `11a3a50e06c8add67c4aed3b740b76ae5ad7d9c2151b1559d83762eb1b3da56c`. [GlobalId search evidence](./ifc-r156-global-id-index-release.md) records immediate exact lookup, structural deletion and Undo in the browser, and agreement with the independent SQLite oracle.

## Proof build R157

The Pages checkout received R157 at 19:31 UTC on 28 December. Its eight payloads total 6,385,824 bytes and match manifest `42f943489890cf51060b423d5e78f9ce85c807a81b27f6c002e073459bd9d7d3`. [Edition-session evidence](./ifc-r157-edition-session-release.md) records the canceled-worker race, packaged-worker Chromium tests, and exact IFC4 and IFC2X3 exports.

## Proof build R158

The Pages checkout received R158 at 19:54 UTC on 28 December. Its eight payloads total 6,405,257 bytes and match manifest `67990b3f21f3b45c3685b04cea71ab82be10cdaeab8802c5e29244cf77b8d98e`. [Earlier property evidence](./ifc-r158-earlier-property-inspection-release.md) records bounded read-only inspection, bilingual notices and exact exports for both earlier editions.

## Proof build R159

The Pages checkout received R159 at 20:16 UTC on 28 December. Its eight payloads total 6,423,952 bytes and match manifest `e881f1f532da3881e8e13a104e18153158ed56f99bc817a8ba1ff48db2a807f8`. [Private property label evidence](./ifc-r159-private-label-release.md) records bilingual native editing, history, local draft replay and exact IFC exports.

## Proof build R160

The Pages checkout received R160 at 20:38 UTC on 28 December. Its eight payloads total 6,438,429 bytes and match manifest `d2404d624e043b2cbe6b1a22b61fb8f1faff712931673b3d8978f1553f5bc0e0`. [Private property scalar evidence](./ifc-r160-private-scalar-release.md) records bilingual native Boolean and exact Integer editing, history, draft restoration and independent verification of the full-width STEP exports.

## Proof build R161

The Pages checkout received R161 at 20:55 UTC on 28 December. Its eight payloads total 6,440,144 bytes and match manifest `df2e58dee5843f8161701dbff09d9ca7385fcb1fc9577a4dcf4d5864faf7f14a`. [Private property text evidence](./ifc-r161-private-text-release.md) records bilingual native multiline editing, byte limits, draft restoration and exact native exports.

R162 staged locally at 21:14 UTC, 28 December. The official IFC4X3 revolved beam Body rendered, could be fit and isolated in Chromium, and exported byte-identical native IFC. The separate Axis remains represented by a partial-preview diagnostic. Eight verified files, 6,446,178 bytes, manifest `933fdaf4b74a9ac1a94595abe6f24918d942d628699ea9bb39045289d571fca6`. See `ifc-r162-revolve-release.md`.

R164 was staged and independently verified on 29 December at 11:11 UTC (eight files, 6,452,306 bytes, `5cb1a336156f5ebc7512d6f6689dafa6f37fdb40b79877413bff313746290b69`). It adds diagnostics navigation that remains available after accepted value-only edits, protects unapplied entity and FILE_NAME text on replacement, and preserves admitted IFCZIP member names. [R164 release and evidence](ifc-r164-release.md)

R165 was staged and independently verified on 29 December at 11:23 UTC (eight files, 6,453,385 bytes, `99c910616fb193cb299084c451bf4a2c3ed081d28e091794cfc04208626f4698`). Full-turn IFC4.3 Body preview and draft-safe entity/mesh selection passed Chromium verification. [R165 release and evidence](ifc-r165-release.md)

R166 was staged and independently verified on 29 December at 11:36 UTC (eight files, 6,457,328 bytes, `0331d9dc07abbe924a44e2ad93c79e910ff160e07b867df1e3eb3c86948ae550`). Field and IFC4.3 property navigation conserve unapplied input; metadata Undo and Redo refresh diagnostic links. [R166 release evidence](ifc-r166-release.md)

R167 was staged and independently verified at 11:45 UTC (eight files, 6,458,870 bytes, `66113cebe3f564b474a718507a234b82d031e5b57f2b50575b9b526ce19713b0`). Earlier properties and spatial/slab routes conserve drafts, and cross-edition file replacement hands off shared property controls correctly. The earlier-edition packaged Workers and Chromium exercised the relevant paths. [R167 release evidence](ifc-r167-release.md)

R168 was staged and independently verified on 29 December at 11:55 UTC (eight files, 6,459,213 bytes, `c10859a864e328c16d262f5d72ef3f056c2e8491b92e9e952ebbf1aced408ca1`). The replacement guard conserves unapplied inspector drafts, polygonal IFC4.3 type geometry renders, and its Chromium native export was byte-identical. [R168 release evidence](ifc-r168-release.md)

R169 was staged and independently verified on 29 December at 12:04 UTC (eight files, 6,460,356 bytes, `505b6cde555215d4c5bb896d218ef1edfea00a3157668e17aeaa3a2f8d507be1`). The type camera fits its geometry and restores the placed camera. The large preview scheduler rejects obsolete publication and stale mesh picks. [R169 release evidence](ifc-r169-release.md)

R170 was staged and independently verified on 29 December at 12:11 UTC (eight files, 6,460,764 bytes, `878c72ec8bda6ac503d7fd94b7bf4b03c2d20cc65cf7847289db38e06d5acaf2`). Browser unload protection now covers unapplied inspector drafts and detaches after reverting or discarding them. [R170 release evidence](ifc-r170-release.md)

R171 was staged and independently verified on 29 December at 12:17 UTC. Fit View and Home preserve orientation while fitting the current bounds, and extruded type geometry previews with an IFC byte-exact Chromium export. [R171 release evidence](ifc-r171-release.md)

R172 was staged and independently verified at 12:22 UTC (eight files, 6,461,694 bytes, `c4b764fec61c7d04a187c77aecef89c7139d9ac91c3f003fe45e8122beb8dcab`). Revolved type geometry uses the declared angle unit, including a full turn in degrees, and exported byte-identical IFC from Chromium. [R172 release evidence](ifc-r172-release.md)

R173 was staged and independently verified on 29 December at 12:28 UTC (eight files, 6,461,902 bytes, `2d3eb0f5926c04f812b5cbcde55bc18b3b8c42b0a8172f85d4499179b325adce`). IFC4.3 faceted BRep type previews include void shells. Chromium rendered the official basin type and exported its exact source. [R173 release evidence](ifc-r173-release.md)

R174 staged and locally authenticated on December 29 at 12:38 UTC. The mapped CSG primitive type preview, targeted browser export, and preserved open gates are documented in the [R174 release record](ifc-r174-release.md).

R175 staged at 12:46 UTC December 29. Mapped Boolean type previews and independent type section controls passed focused verification. The broad browser sweep is open after the first slice found failures. See the [R175 release record](ifc-r175-release.md).

R176 staged at 12:56 UTC December 29. Type geometry supports distance measurement with section and view reset verified in Chromium. The broader regression sweep remains open. See the [R176 release record](ifc-r176-release.md).

R177 staged at 13:02 UTC December 29. The full standalone inventory passed 71 checks across 57 files and 716 assertions; the duplicate-draft fix passed browser and focused checks. Owner-native acceptance and shared multi-user evidence remain open. See the [R177 release record](ifc-r177-release.md).

R178 staged at 13:11 UTC December 29. Native custom-property and wall-opening creation consume their submitted drafts and pass the actual browser navigation and export check. See the [R178 release record](ifc-r178-release.md).

R179 staged at 13:18 UTC December 29. Straight swept disks and hollow pipes are verified in placed and mapped type previews. See the [R179 release record](ifc-r179-release.md).

R180 staged at 13:30 UTC December 29. Optimized section visibility and projection preserve both directions and the native download. See the [R180 release record](ifc-r180-release.md).
