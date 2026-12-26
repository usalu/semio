#!/usr/bin/env python3
"""🧊️ Version 2's frozen tree l2n: the freeze of l2 with its own root, manifest and provenance, plus the four patches on
top. `freeze <overlay-manifest>` writes, `check` compares; landing goes through `landing-l2-merged-2026-12-24.py`."""
import pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
source = (HERE / "freeze-l2-2026-12-24.py").read_text(encoding="utf-8")
for old, new in (
    ('"/private/tmp/l2"', '"/private/tmp/l2n"'),
    ('"landing-l2-2026-12-24.manifest.json"', '"landing-l2n-2026-12-24.manifest.json"'),
    ('"l2-provenance-2026-12-24.md"', '"l2n-provenance-2026-12-24.md"'),
    ('"worker-turn-budget"]', '"worker-turn-budget", "l2n-delta-on-l2", "transpile-receipt-optimization-on-l2n", "surface-paint-transform-split", "long-operation-rebase-queued-laws", "undo-during-import-on-queued-laws", "static-site-ask-before-supersede-on-l2n", "surface-engine-fix-on-l2n", "terrain-counts-field-on-l2n", "dag-duplicate-silhouette-on-l2n", "terrain-overlay-from-live-on-l2n", "preview-transform-css-on-l2n", "bound-transaction-law", "window-topology-token-release-on-l2n", "stock-renewal-cumulative-law-on-l2n", "l2n-stroke-argument-press", "site-host-crossing-on-p6", "sunset-example-on-l2n", "tool-keys-everywhere-on-l2n", "no-pixel-layer-notice-on-l2n", "folder-never-overwritten-on-l2n", "reopen-after-image-import-on-l2n", "l2n-mounted-browser-stroke-law", "stroke-law-uses-press-on-l2n", "l2n-press-no-gesture-fallback", "scrub-reserved-arguments-law-on-l2n", "raster-close-copy-grant-on-l2n", "retirement-in-pages-on-l2n", "operation-bound-follows-edit-on-l2n", "local-operation-payload-bound-on-l2n", "guest-port-operation-bound-on-l2n", "receiving-in-hydration-on-l2n", "operation-bound-law-sizes-on-l2n", "receiving-stall-names-quote-on-l2n", "one-operation-limit-on-l2n", "one-operation-limit-laws-on-l2n", "stall-text-type-fix-on-l2n", "batched-receiving-on-l2n", "staged-birth-missing-fields-on-l2n", "undo-follows-person-on-l2n", "dropped-stroke-notices-on-l2n", "every-field-born-law-on-l2n", "image-request-retry-on-l2n", "refused-command-retired-on-l2n", "refused-command-followup-on-l2n", "bake-turn-work-on-l2n", "select-turn-work-on-l2n", "export-turn-work-on-l2n", "input-order-on-l2n", "wire-fragments-on-l2n", "wire-fragments-grant-fix-on-l2n", "actor-person-facade-on-l2n", "many-steps-per-visit-on-l2n", "start-on-brush-on-l2n", "canvas2d-chunked-pictures-from-live-on-l2n", "jpeg-runs-on-l2n", "turn-work-proof-contracts-on-l2n", "asset-hash-chunk-on-l2n", "actor-wire-length-prefix-on-l2n", "poisoned-birth-law-on-l2n", "paint-only-fallback-on-l2n", "paint-only-fallback-law-on-l2n", "turn-throughput-on-l2n", "actor-wire-bounds-on-l2n"]'),
):
    assert old in source, old
    source = source.replace(old, new)
if sys.argv[1:2] == ["apply"]:
    sys.exit("land with landing-l2-merged-2026-12-24.py")
PATCHED = [
    ("image-limits-on-l2-2026-12-24.patch", "f7ea2d7e251a827eeaf5973fbdd47d3ebddde01831dda549e38ce5461f164851"),
    ("long-operation-rebase.patch (accepted version, file since replaced in the ticket)", "4dcfa6fe63541ee85280b4eb4a6672c8f91187e31da9767dd4ac07209a03e452"),
    ("transient-notice-withdraws-unavailable.patch", None),
    ("law-bare-identity-reexport-on-l2.patch", None),
    ("long-operation-rebase-followup.patch", "9d1b1b7345344f89636f0bac01626021a305d5920b83d9a6d828e98a039edca9"),
    ("mounted-tests-split-on-l2n.patch", None),
    ("json-import-combined-budget-on-l2n.patch", None),
    ("transpile-receipt-optimization-on-l2n.patch", "f7534dd66940843c87d1863442b2b9f0b91ee79ab442d4099e01fb26bf9bcd8c"),
    ("surface-paint-transform-split.patch", "5bf422b1e0f27cd3aa7c56a6dc52fd62e8ae3c648a55a119f014e737ae2c0c3b"),
    ("long-operation-rebase-queued-laws.patch", "8284ddcadd7dde6b2aa8fb87d6ffacbf57c1c287b1e5d30645c97e374f63c7df"),
    ("undo-during-import-on-queued-laws.patch", "bb66e9eaede406aa840efacb690b47c514d689b42ace2b5e51734e506501f39d"),
    ("static-site-ask-before-supersede-on-l2n.patch", "c448cb7858d604bf3ed4c38d54029edfc568f29efdfbfedf5901a34f40bc994f"),
    ("surface-engine-fix-on-l2n.patch", None),
    ("terrain-counts-field-on-l2n.patch", "c168affa23068fe09caac38b929b925be337948759ce03ff8a03c5c9f6ed3f25"),
    ("dag-duplicate-silhouette-on-l2n.patch", "4af47532c34e82e7cf128a39b7d1e904f84614a1ed3398d479ed176d06b30045"),
    ("terrain-overlay-from-live-on-l2n.patch", "7fbfcb4917dcf5dc39707599490ff80a8c02ff8a3a73312442d366a0ffda9c8e"),
    ("preview-transform-css-on-l2n.patch", "73ae1c04d43d43bd206b769f58f99e7be8228b480f2cdcb879ac7a784b19860f"),
    ("bound-transaction-law.patch", "f20ec28adc96ef3ac80c9686e32c46ab1962a91074c8e7cb5b0f51fe22cedad1"),
    ("window-topology-token-release-on-l2n.patch", "15b7974e58152946b0cb9c2c2cb24a428c444adf0c7c8263ae8cdbf98d54080c"),
    ("stock-renewal-cumulative-law-on-l2n.patch", "5add47cf49922e44b23d19ce3fa45588727b5394d97021b9d8d7380a9d8ad1f8"),
    ("l2n-stroke-argument-press.patch", "b6ec146b0cc45d58f1d2bdf04bfed97e0672883e6c3dc58157e72850705dc0cb"),
    ("site-host-crossing-on-p6.patch", "59c40f3b62d8e2d745cf1f199e706061085cc74df45564af60fcd6c47f8cb5d3"),
    ("sunset-example-on-l2n.patch", "f4432d990767b8a07bef72d5a0626428cb9ce330f2ed23c30be4ad4cc21a0630"),
    ("tool-keys-everywhere-on-l2n.patch", "bd4aadb31612b2a4586f546fbba8256adc68696885161876fc11de357b7c7957"),
    ("no-pixel-layer-notice-on-l2n.patch", "8bf6b64f57678bb85dad31ee4d0dcd30986e82c7ece66b54938c10b3687e9be6"),
    ("folder-never-overwritten-on-l2n.patch", "e5a1f746a951de06a2e622857fb843c2917d953ec9d89bf7007763f3b0ab9f2e"),
    ("reopen-after-image-import-on-l2n.patch", "b06cc35952497eed0a63351ebe3b877ae2c4920a74f2e7ddd7524fc597499d96"),
    ("l2n-mounted-browser-stroke-law.patch", "88d71cbdae267de3ed691fb58d84265394bf3788b833fce5143315895f5dc3f6"),
    ("stroke-law-uses-press-on-l2n.patch", "872b0fe0f17c2713c87a9505f3ca2555d57d9d5e6c67570182910be314fefe53"),
    ("l2n-press-no-gesture-fallback.patch", "e01853a3b157e0d500c0dcf70740eae18c51dbe182788efefe4cfe2f8781c2ac"),
    ("scrub-reserved-arguments-law-on-l2n.patch", "dc71feb14e0a29a93d8d420437fc34649d5987b41ce77f6accc9212fa8a498c0"),
    ("raster-close-copy-grant-on-l2n.patch", "b1307be78f78fc953acfadf08c74b7df21bfe1016029d6a626c63954cb1a3e58"),
    ("retirement-in-pages-on-l2n.patch", "404672966000fbab7154486ae62ab89c7c548eb6fdfb29151baf38ccdd137a13"),
    ("operation-bound-follows-edit-on-l2n.patch", "00b3d3fb0a1e6e26c23766357bfae22943f0aa7b59c061eae7fc14854c9dc9f0"),
    ("local-operation-payload-bound-on-l2n.patch", "3d4c927c056abcf6495f1c919dfe2d281b43827493e8be4178bfa617b57f39e2"),
    ("guest-port-operation-bound-on-l2n.patch", "c954862309c5bb9c36f7d44ef968b088f7b202a33af21ee84c6e539754d3ed12"),
    ("receiving-in-hydration-on-l2n.patch", "234c5a4dd41014234007acaf5e17c1944dc988feee758ef9a14f2e9cb4a88a15"),
    ("operation-bound-law-sizes-on-l2n.patch", "315f90c38a3dfcfde060dabfe74ec28df1157c70e92d2ad144b76ba9786c63a2"),
    ("receiving-stall-names-quote-on-l2n.patch", "d833aa67f298a07d7e328b4e9aeeebbe6e0f69f715b9a29b31ce7f785afa5cf6"),
    ("one-operation-limit-on-l2n.patch", "80ad51378cec55815cd173b44e3e4d208561c3daa991124583cd301aba144949"),
    ("one-operation-limit-laws-on-l2n.patch", "4f8354efd7072139815eeccef109849c90c0e0a7a27fb8c28a3485cdebaf59bd"),
    ("stall-text-type-fix-on-l2n.patch", "a347930435bfcbe8a763e050524718d539f8ae1b9fd44dba8e084d2cec577518"),
    ("batched-receiving-on-l2n.patch", "2b7818bcb1cfad45255494adeb0674218396aede829a5e29093fbdf2d0df8fd7"),
    ("staged-birth-missing-fields-on-l2n.patch", "e0ae835d61961f82fbc28bb13ab74d11ff6cde006119d43b91796cc32f7b9180"),
    ("undo-follows-person-on-l2n.patch", "9b1ad469b12a5bc23746feda4d661dc67d4cfabe7c2eb287f59f18752e07e964"),
    ("dropped-stroke-notices-on-l2n.patch", "e42ad18274204b0b2777a18df8749c2bb5d9ee11cc6927dc2214a2b7f669371a"),
    ("every-field-born-law-on-l2n.patch", "e9a9eac6213c80edcb0e956ad595d14c8e3cd6652859b748365b40c730479266"),
    ("image-request-retry-on-l2n.patch", "27a81f2ee11e17a7c50cd2573e8115b9d2b6c27deaf4dfb98e8a95658071a16e"),
    ("refused-command-retired-on-l2n.patch", "3a2e35e8844633fbf04f59caca5cdefa99d0a317f673c6d59a9a1f7c79498237"),
    ("refused-command-followup-on-l2n.patch", "2b4610f34a21b34647ec5789761702229a9276a589b8b40fa8713730425290d3"),
    ("bake-turn-work-on-l2n.patch", "26099b7e27565fe0ef849bc672898a0b30f0aee52cdbe33a7765b2902e06e4d8"),
    ("select-turn-work-on-l2n.patch", "d94472366496b22e42fd06e5d91ece6fe732a9f76fd08176e317ab9be98b7bec"),
    ("export-turn-work-on-l2n.patch", "43207a9fa403a3e4421fe1819cd5e5494dc1c4a3cbc4f4569d089d065e7d8bc5"),
    ("input-order-on-l2n.patch", "56097acd9d1a84c0c09aeecb79d7bdabaef60aaf71343b8a0d207a31981f19eb"),
    ("wire-fragments-on-l2n.patch", "0efcb8c6747221e03faa11980f5d59f2ae21a9e8dbfb65d53af0a9f0dda2944d"),
    ("asset-hash-chunk-on-l2n.patch", "1b7208820116a53105a23230c03ad5be53501e5cdb185f29e7c1d3518d9013a4"),
    ("actor-wire-length-prefix-on-l2n.patch", "2b059b4adfb03b374f93f6023e1754b811f83e9e659f390dfa10beef013779b8"),
    ("poisoned-birth-law-on-l2n.patch", "2108ff654908f047db97e9eeb969e63d3325f4141754793ef785de26d4235ed4"),
    ("paint-only-fallback-on-l2n.patch", "ad933610b3d2162f1d4fb177e132dcb0b10486be0fe12a56aa3b202801b60841"),
    ("paint-only-fallback-law-on-l2n.patch", "97f312bc1feba6e57b82a21f636798c5624225f2471a698dd970c4f9310b3214"),
    ("turn-throughput-on-l2n.patch", "462bd9327d3ca699ac36b7c2773f8b70552a0eaa9c1ce4dd8ccddfd6eb747402"),
    ("actor-wire-bounds-on-l2n.patch", "b450b58d6ad9bf15c5fe5f56e921270ee0605557bca180fa35db7836a20a8144"),
    ("wire-fragments-grant-fix-on-l2n.patch", "fbb9b0fddc13b779ac9ba3fda00a41c40e4c5c2a48ef8ab61139dc57c43d7da4"),
    ("actor-person-facade-on-l2n.patch", "10a10b65ec74db1b1eb8b0360538a473880f90aac709bc000d3553dce22fb705"),
    ("many-steps-per-visit-on-l2n.patch", "5322a7c1b5a1cae7dda5497d0f27724bee11d38ccb18b839169d8dba999e3ea8"),
    ("start-on-brush-on-l2n.patch", "efb8e727c1418e456aceb3959e8c49452c2d0a680fe4ea4e8981c177df3e17e6"),
    ("canvas2d-chunked-pictures-from-live-on-l2n.patch", "8b97b93cb1eabe846de38043e48e9fca8bfd3f2194b3e302de72de9e9e7fcf3b"),
    ("jpeg-runs-on-l2n.patch", "970e55c833bb31043f1025969459d7cd448e008fb135026022945a4e7dde9380"),
    ("turn-work-proof-contracts-on-l2n.patch", "1b1e65ed7049338c626ebb1d1d0b6eb3b4b67d45f0582dec186a458778e7c1ca"),
]
exec(compile(source, "freeze-l2n", "exec"), {"__name__": "__main__", "__file__": str(HERE / "freeze-l2-2026-12-24.py")})
if sys.argv[1:2] == ["freeze"]:
    import hashlib, json
    manifest = HERE / "landing-l2n-2026-12-24.manifest.json"
    document = json.loads(manifest.read_text(encoding="utf-8"))
    document["patches"] = [{"patch": name, "sha256": known or hashlib.sha256((HERE / name).read_bytes()).hexdigest()} for name, known in PATCHED]
    manifest.write_text(json.dumps(document, ensure_ascii=False, indent=1), encoding="utf-8")
