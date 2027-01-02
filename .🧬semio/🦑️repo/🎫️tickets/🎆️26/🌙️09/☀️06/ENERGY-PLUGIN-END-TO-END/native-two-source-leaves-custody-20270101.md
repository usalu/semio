# Two missing native source leaves

Read-only audit of static preflight 20270101T125205033Z-75254-yc5ba2. No source was mounted or native build started.

## Original media cursor

Live parent 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🎞️media/🦀️.rs SHA256 01062f5e4065930e57490a956b7ca4fc8fe7f309be71258257aa4683ea41f63b mounts absent 📤️original-media-cursor/🦀️.rs and reexports OriginalIntrinsicMedia, OriginalMediaBuffer, OriginalMediaCursor and OriginalMediaRecipient. Eight-origin advertised journal search 20270101T125343839Z-77668-fgxkte found g1-m16 published source SHA256 60d9450af902ecf48072ca1c6e64ba6834e83f441878a9b048ebc740db038e75, 39604 bytes, HLC 1798806062158, set 1798806061978-000000-g1-m16. The same set contains absent sibling 🔣️.json SHA 5b078f9662dd7a26f29d5e99ab1add48bcadadbf62059729cf271d03617ba285, 685 bytes. SHA and lengths verified on published blobs in 20270101T125358393Z-77989-gb5m5j and 20270101T125414094Z-78312-b3c8pw. Three include_str test sites use that exact sibling. Parent live hash was subsequently published by same origin at 1798806150353; a newer parent 2279bb08... also exists, so do not replace parent without reconciling live changes. Source imports the parent result types and framework job/value source bindings; validate actual source closure and tests after any authorized restoration.

## Composite face walk

Live 🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧩tessellation/🪟️axial-face-preview/🦀️.rs SHA 63cf9ea9ba0c06bd6e6774d772e89ce40d68148a89275dfa8103aca51cabacbd mounts absent 🧭️composite-face-walk/🦀️.rs, reexporting CompositeFaceEvent, CompositeFaceKind and CompositeFaceWalk. Parent exact SHA is advertised g1-m21 HLC 1798797177123. Bounded advertised search 20270101T125343837Z-77667-6hgqa4 found no leaf. Direct read-only g1-m21 peer 20270101T125428314Z-78558-mm2gzl returned 4620 bytes SHA 108ebd069cd9d4501a64032cf769c85d3bfb9fdb2e9414efa521e3fe3a8069b2; same peer parent exactly matches live. g1-m07 and m16 parent match but lack leaf. No module/include children were seen in the peer leaf. This is authenticated peer worktree evidence, not published blob evidence.

At 12:54 claim-who reported the two missing media paths, their parent, the BREP leaf and parent unheld; stale queue 2811. Claims and peer contents may change. Test/closure checks are still required.
