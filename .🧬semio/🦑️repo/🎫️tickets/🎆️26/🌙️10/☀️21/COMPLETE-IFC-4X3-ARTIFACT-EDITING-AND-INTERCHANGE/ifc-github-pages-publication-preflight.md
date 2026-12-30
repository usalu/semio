# GitHub Pages publication preflight

The local publication checkout is `/Users/ueli/Documents/ifc.semio-tech.com` on `⛳wip`, tracking the same branch at the `usalu/ifc.semio-tech.com` remote. R129 is fully staged on disk as the eight pinned payloads and manifest. They are the only untracked files in the checkout (read-only checks `20261228T112032912Z-68891-884yf4` and `20261228T112032912Z-68892-189gxs`). The existing README is tracked. Asset loading uses paths relative to the HTML and module, and the custom-domain target is `ifc.semio-tech.com` (`20261228T112112623Z-71166-h0fu4j`).

The [public repository](https://github.com/usalu/ifc.semio-tech.com) still shows its initial README commit. Unauthenticated public deployment history returned HTTP 200 with an empty list. The public GitHub Pages project URL returned 404, DNS resolves the custom domain by CNAME to `usalu.github.io`, and the custom domain presented a certificate with a different hostname (`20261228T112106258Z-70775-bg2m21`). A read-only authenticated Pages settings request returned HTTP 401 (`20261228T112039671Z-69218-1w433w`). Public endpoints do not establish which publishing source, if any, is selected. No live publication was observed.

The repository already has a shipping branch and a built static tree. If GitHub Pages uses branch publishing, the matching source is `⛳wip` at `/(root)`; `.nojekyll` ensures GitHub deploys the prepared assets without rerunning Jekyll. The repository owner controls the publishing settings. [GitHub Pages publishing source](https://docs.github.com/en/pages/getting-started-with-github-pages/configuring-a-publishing-source-for-your-github-pages-site)

After an owner commit, push and deployment, the acceptance is HTTPS with a matching certificate followed by a byte comparison of the six publicly served editor payloads against the accepted local eight-file manifest. Verify in a clean browser at the custom domain as well, since these probes assessed only local assets and prepublication remote state.

`ifc-published-pages.ts` performs that exact HTTPS comparison with normal certificate and hostname validation, no redirect following and a response size bound for each file. The local pin covers all eight files, including `.nojekyll` and `CNAME`, which control publishing and are not editor payloads. Neutral cases passed 7/7 in `20261228T112340351Z-77192-vd8q35`, with expected digests generated independently by Bun. An exact live invocation resumed from the accepted R129 pin and independently reproduced the hostname-certificate mismatch at the first public payload (`20261228T112345817Z-77452-yiv5kg`).

The exact R131 prepublication check used candidate pin `a0591958d66939dfccbd295ed1d6d1089d4cdc6438d9c9990cca8d8c31c6350e` and still received a certificate hostname mismatch from the public custom domain in `20261228T121523104Z-44828-c7u139`. The user’s local Pages checkout had the exact R131 release staged on disk. A subsequent byte inventory verified the same eight payloads and 6,330,175 bytes (`20261228T131235259Z-35054-if06n0`); the independent HTTPS check again stopped on the custom-domain certificate hostname (`20261228T131235273Z-35053-khego3`).

R132 is now staged and byte-verified in the Pages checkout (`20261228T133716832Z-38768-2fapvh`, `20261228T133729976Z-38987-io9h2g`). The exact R132 pin `c05d673d234f2a3c6b8a586e8e7a761750dbac89500157ba71933382cb90823a` again stopped at certificate hostname validation at the public custom domain (`20261228T134200718Z-50143-c52wfb`). The verifier also received HTTP 404 from the default GitHub Pages project endpoint in `20261228T140642266Z-2453-wbpekl`. Both checks queried the exact independently authenticated R132 payload list.

## Public status at 14:48 UTC

Regular validated HTTPS gave 404 from the default Pages project and `ERR_TLS_CERT_ALTNAME_INVALID` from the custom domain (`20261228T144838927Z-21072-vou6k3`). R135 subsequently replaced the R132 checkout at 14:55 UTC with focused actual browser acceptance. Independent on-disk verification passed `20261228T145526231Z-58794-7fwk1d`. R132 remains the previously broad-tested rollback checkpoint. No commit, push or live publication was made by the operator.

R136 replaced the R135 local checkout at 15:20 UTC (`20261228T152038239Z-61660-wy07vn`). The ordinary source build and installed checkout matched the verified eight-file R136 inventory, `32f4a0439b5bcb70bc637463c6cfbfe3a1f7c936ed2ded75e50dafdfbf65b721` (`20261228T152044244Z-62488-ifh8aq`). R135 remains an authenticated prior local checkpoint. Validated HTTPS after the R136 stage still returned 404 from the default Pages project and a certificate hostname mismatch from the custom domain (`20261228T152320564Z-68682-q49wkr`).

## Local R137 checkpoint

At 15:45 UTC the exact R137 standalone candidate replaced R136 in the local Pages checkout. The eight-file manifest is `6743c9019d02e690526c978b896a211fb797dc7ce76e0ce0eddb64eba46ad374` (`20261228T154506169Z-23279-oaouhv`, independently verified `20261228T154513057Z-23406-rnb8w5`). The user retains commit and push. A new standard HTTPS HEAD check at 15:54 UTC returned HTTP 404 from the default Pages project and `ERR_TLS_CERT_ALTNAME_INVALID` from the custom domain (`20261228T155400438Z-36991-munymc`). No public asset was retrieved.

## Local R138 checkpoint

R138 replaced R137 at 16:19 UTC. The installed files matched their independently authenticated manifest `b65ade48180d58baea10d6d062bde5e720635e6294231a679b82374e427a65ac` (`20261228T161914339Z-76365-hn4be0`, `20261228T161921766Z-76543-2jkxmq`). Regular HTTPS at 16:21 again returned 404 from the GitHub Pages project and a certificate hostname mismatch from the custom domain (`20261228T162140349Z-79725-muxmw2`). The user retains commit and push.

## Local R139 checkpoint

R139 replaced R138 at 16:38 UTC. The installed files matched manifest `35de2b359a19e48ce24905ba4603b9d158efe33cabed85d13364e0f0a1af8b57` (`20261228T163805520Z-4735-i3cl9b`, `20261228T163812082Z-4893-1f0gi1`). The latest public checks are the regular HTTPS results above, and the user retains commit and push.

## Local R140 checkpoint

R140 replaced R139 at 16:54 UTC. Independent on-disk verification matched all eight payloads and manifest `a7fad282f8c57b72548f59037770f8b8de88f758f0f4dc5056353a2f931f4db0` (`20261228T165430360Z-34714-vnqkw7`). Regular HTTPS at 16:56 UTC returned HTTP 404 from the default Pages project and a certificate hostname mismatch from the custom domain (`20261228T165617090Z-38079-18uyr1`). The user retains commit and push.

## Local R141 checkpoint

R141 replaced R140 at 17:04 UTC. Independent on-disk verification matched all eight payloads and manifest `7c90d0f7edfb50f509fdffb1f15b61b7c16068fb20f5407184f3e4d5cbe50350` (`20261228T170411389Z-51561-nd3uqh`). The most recent regular public HTTPS results remain the R140 checks above. The user retains commit and push.

## Local R142 and R143 checkpoints

R142 replaced R141 at 17:10 UTC and matched manifest `ddded9de3520d69476ecf454f66cde4cb163e5adf40a5a352aff4bd2a941690d` (`20261228T171013030Z-60981-grh6th`). R143 replaced it at 17:12 UTC and matched manifest `5b3954bb30a268c869293b1519de4693a1d5e93e67de9ebf80bef64e710a687d` (`20261228T171257598Z-66112-tzivcu`). The user retains commit and push.

## Local R144 checkpoint

R144 replaced R143 at 17:22 UTC and matched manifest `2d7edd6219af9c08aaf994f0d40cd76cf84086e2b66aca9d06c3da3761115eaa` (`20261228T172212167Z-81718-qvq5ko`). The user retains commit and push.

## Local R145 checkpoint

R145 replaced R144 at 17:30 UTC and matched manifest `fdd956de7332f7bdcb0f0bb57950b12ed3cb0ff2311e310235870d51a5e19916` (`20261228T173055728Z-95328-i0fmvo`). Regular HTTPS at 17:24 UTC returned HTTP 404 from the default Pages project and a certificate hostname mismatch from the custom domain (`20261228T172404283Z-84896-suh6u8`). The user retains commit and push.

## Local R146 checkpoint

R146 replaced R145 at 17:38 UTC and matched manifest `480f1443d158edd0f57c8979febed5eb7120c51fd1e33c00457e573da36d6c6c` (`20261228T173835112Z-7089-dnooe1`). The latest public HTTPS results remain the regular 17:24 UTC checks above. The user retains commit and push.

## Local R147 checkpoint

R147 replaced R146 at 17:52 UTC and matched manifest `c7ceeeaf2c8f21e68ee77ec36616805bd7dc393c6b756b4a8f576fa2bce1c183` (`20261228T175230246Z-38168-aci4ii`). The user retains commit and push.

## Local R148 checkpoint

R148 replaced R147 at 18:02 UTC and matched manifest `c3d1c08d66a820b8557c349f8fc31895fda89c6226cf51fd4f9d3986666146fa` (`20261228T180221460Z-54016-aqiyck`). The user retains commit and push.

## Local R149 checkpoint

R149 replaced R148 at 18:09 UTC and matched manifest `4ccab9b70af79f5572b21fa082db913c5c8f3578e55cc751da6f5792147a4026` (`20261228T180910400Z-61192-ovpom2`). The user retains commit and push.

## Local R150 checkpoint

R150 replaced R149 at 18:16 UTC and matched manifest `e0358f9e71188a39489daa303de5e29c6a1083d8df7c4f8c5a291d4dc02c89cf` (`20261228T181608617Z-69553-6k4r1o`). The user retains commit and push.

## Local R151 checkpoint

R151 replaced R150 at 18:20 UTC and matched manifest `4bed6311062bc9e96f83c461d868360e0a5cec05609a1c98ca6d78275d1d46fb` (`20261228T182002566Z-75761-4pzy7a`). The user retains commit and push.

## Local R152 checkpoint

R152 replaced R151 at 18:40 UTC and matched manifest `a4fef1b2992823b91f654855f2827d4f26e0f5a859fd38db42666d92b307f12b` (`20261228T184031042Z-15134-cbz4cr`). The user retains commit and push.

## Local R153 and R154 checkpoints

R153 replaced R152 at 18:51 UTC and matched manifest `fc06ea784897a70cb7657d8fa3e24a9529b247d16cf63c86d8e13f8c59e9bf83` (`20261228T185144784Z-38724-x0j334`). R154 replaced it at 18:57 UTC and matched manifest `6d006901d82e7f371ff50039b7126a02cf4d59deb7b89d45aca4d4f3feef9992` (`20261228T185715614Z-50191-3qcet2`). The user retains commit and push.

## Local R155 checkpoint

R155 replaced R154 at 19:13 UTC and matched manifest `e0e96b13cf727094037842bc7ec184ec0d4e926ec50e1c7194e9a3f61f3d2ca3` (`20261228T191354080Z-49926-9smzal`). The most recent public HTTPS check returned HTTP 404 for the project URL and a certificate hostname mismatch for the custom domain (`20261228T185945852Z-54831-oqunrn`). The user retains commit and push.

## Local R156 checkpoint

R156 replaced R155 at 19:26 UTC and matched manifest `11a3a50e06c8add67c4aed3b740b76ae5ad7d9c2151b1559d83762eb1b3da56c` (`20261228T192604262Z-60657-q1h53o`). The user retains commit and push.

## Local R157 checkpoint

R157 replaced R156 at 19:31 UTC and matched manifest `42f943489890cf51060b423d5e78f9ce85c807a81b27f6c002e073459bd9d7d3` (`20261228T193114219Z-73404-5p3jlf`). The user retains commit and push.

## Committed branch and live delivery at 19:44 UTC

The public branch `⛳wip` points to commit `a0c021863d9894a4ea79c1ba7f9c2cef4a166abc` (`20261228T194423233Z-858-h1egd5`). Its committed manifest matches R151 (`20261228T194442031Z-1350-hh2u8o`). The staged R157 checkout has five worktree modifications against that commit (`20261228T194113633Z-94038-3o3kga`). No agent committed or pushed this task's changes.

The public project Pages URL still returned HTTP 404. The custom HTTPS endpoint still presented a certificate hostname mismatch (`20261228T194133587Z-94712-byoqhb`). Anonymous deployment and workflow history returned zero entries, and the public Pages settings request returned 404 (`20261228T194423233Z-858-h1egd5`). This confirms the branch is public and the site is not live at the tested endpoints. It does not expose the owner's configured Pages publishing source.

## Local R158 checkpoint

R158 replaced R157 at 19:54 UTC and matched manifest `67990b3f21f3b45c3685b04cea71ab82be10cdaeab8802c5e29244cf77b8d98e` (`20261228T195449236Z-22933-4zj8sl`). The public branch and live Pages check above concern the previous user commit. The user retains commit and push.

## Local R159 checkpoint

R159 replaced R158 at 20:16 UTC and matched manifest `e881f1f532da3881e8e13a104e18153158ed56f99bc817a8ba1ff48db2a807f8` (`20261228T201644937Z-11603-kgb5du`). See [the R159 release record](ifc-r159-private-label-release.md). The user retains commit and push.

## Local R160 checkpoint

R160 replaced R159 at 20:38 UTC and matched manifest `d2404d624e043b2cbe6b1a22b61fb8f1faff712931673b3d8978f1553f5bc0e0` (`20261228T203900915Z-82031-yzhh2b`). See [the R160 release record](ifc-r160-private-scalar-release.md). The user retains commit and push.

## Local R161 checkpoint

R161 replaced R160 at 20:55 UTC and matched manifest `df2e58dee5843f8161701dbff09d9ca7385fcb1fc9577a4dcf4d5864faf7f14a` (`20261228T205503068Z-33551-ih2b38`). See [the R161 release record](ifc-r161-private-text-release.md). The user retains commit and push.

R162 staged locally at 21:14 UTC, 28 December. The official IFC4X3 revolved beam Body rendered, could be fit and isolated in Chromium, and exported byte-identical native IFC. The separate Axis remains represented by a partial-preview diagnostic. Eight verified files, 6,446,178 bytes, manifest `933fdaf4b74a9ac1a94595abe6f24918d942d628699ea9bb39045289d571fca6`. See `ifc-r162-revolve-release.md`.

Managed static bundle configuration was checked while preparing native site promotion. The UI build owner `🌐️site-html/🟦️.ts` writes the empty static-host marker unconditionally and emits the `index.html` and `404.html` aliases (20261228T211941096Z-75112-hbv21q). Native candidate inspection requires the three regular files. This is a source proof only until a genuine managed candidate exists. GitHub documents the empty `.nojekyll` marker for a static generator published from a branch. [GitHub Pages static site generators](https://docs.github.com/en/pages/getting-started-with-github-pages/creating-a-github-pages-site#static-site-generators)

R164 was staged and independently verified on 29 December at 11:11 UTC (eight files, 6,452,306 bytes, `5cb1a336156f5ebc7512d6f6689dafa6f37fdb40b79877413bff313746290b69`). It adds diagnostics navigation that remains available after accepted value-only edits, protects unapplied entity and FILE_NAME text on replacement, and preserves admitted IFCZIP member names. [R164 release and evidence](ifc-r164-release.md)

Read-only external verification at 11:13 UTC on 29 December returned HTTP 404 for the GitHub project Pages URL, a TLS hostname mismatch for the custom domain, and branch head `a0c021863d9894a4ea79c1ba7f9c2cef4a166abc` for `⛳wip` (20261229T111336070Z-62794-jl3wkh). Local R164 has its independently verified checkout manifest. [Project Pages URL](https://usalu.github.io/ifc.semio-tech.com/) · [custom domain](https://ifc.semio-tech.com/) · [branch](https://github.com/usalu/ifc.semio-tech.com/tree/%E2%9B%B3wip)

R165 was staged and independently verified on 29 December at 11:23 UTC (eight files, 6,453,385 bytes, `99c910616fb193cb299084c451bf4a2c3ed081d28e091794cfc04208626f4698`). Full-turn IFC4.3 Body preview and draft-safe entity/mesh selection passed Chromium verification. [R165 release and evidence](ifc-r165-release.md)

R166 was staged and independently verified on 29 December at 11:36 UTC (eight files, 6,457,328 bytes, `0331d9dc07abbe924a44e2ad93c79e910ff160e07b867df1e3eb3c86948ae550`). Field and IFC4.3 property navigation conserve unapplied input; metadata Undo and Redo refresh diagnostic links. [R166 release evidence](ifc-r166-release.md)

R167 was staged and independently verified at 11:45 UTC (eight files, 6,458,870 bytes, `66113cebe3f564b474a718507a234b82d031e5b57f2b50575b9b526ce19713b0`). Earlier properties and spatial/slab routes conserve drafts, and cross-edition file replacement hands off shared property controls correctly. The earlier-edition packaged Workers and Chromium exercised the relevant paths. [R167 release evidence](ifc-r167-release.md)

R168 was staged and independently verified on 29 December at 11:55 UTC (eight files, 6,459,213 bytes, `c10859a864e328c16d262f5d72ef3f056c2e8491b92e9e952ebbf1aced408ca1`). The replacement guard conserves unapplied inspector drafts, polygonal IFC4.3 type geometry renders, and its Chromium native export was byte-identical. [R168 release evidence](ifc-r168-release.md)

R169 was staged and independently verified on 29 December at 12:04 UTC (eight files, 6,460,356 bytes, `505b6cde555215d4c5bb896d218ef1edfea00a3157668e17aeaa3a2f8d507be1`). The type camera fits its geometry and restores the placed camera. The large preview scheduler rejects obsolete publication and stale mesh picks. [R169 release evidence](ifc-r169-release.md)

R170 was staged and independently verified on 29 December at 12:11 UTC (eight files, 6,460,764 bytes, `878c72ec8bda6ac503d7fd94b7bf4b03c2d20cc65cf7847289db38e06d5acaf2`). Browser unload protection now covers unapplied inspector drafts and detaches after reverting or discarding them. [R170 release evidence](ifc-r170-release.md)

R171 was staged and independently verified on 29 December at 12:17 UTC. Fit View and Home preserve orientation while fitting the current bounds, and extruded type geometry previews with an IFC byte-exact Chromium export. [R171 release evidence](ifc-r171-release.md)

R172 was staged and independently verified at 12:22 UTC (eight files, 6,461,694 bytes, `c4b764fec61c7d04a187c77aecef89c7139d9ac91c3f003fe45e8122beb8dcab`). Revolved type geometry uses the declared angle unit, including a full turn in degrees, and exported byte-identical IFC from Chromium. [R172 release evidence](ifc-r172-release.md)

R173 was staged and independently verified on 29 December at 12:28 UTC (eight files, 6,461,902 bytes, `2d3eb0f5926c04f812b5cbcde55bc18b3b8c42b0a8172f85d4499179b325adce`). IFC4.3 faceted BRep type previews include void shells. Chromium rendered the official basin type and exported its exact source. [R173 release evidence](ifc-r173-release.md)
