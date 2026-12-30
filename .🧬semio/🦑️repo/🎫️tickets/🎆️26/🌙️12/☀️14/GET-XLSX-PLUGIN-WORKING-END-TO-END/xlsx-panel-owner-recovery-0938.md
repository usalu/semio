# Release source recovery and document ownership

Release run `20261228T091223315Z-27074-ljg28q` exited 75 after 35 durable owner checkpoints. Its planning snapshot had the Panel component test but lacked its keyboard fixture. The retry `20261228T093225595Z-72689-vs7hzm` initially waited for a missing retained Flow graph import. It continued with the authorized live-tree fallback after the snapshot consistency deadline and has started the graph worker.

The Panel hook fixture surfaced on g1-m17. I restored its exact bytes and gave the separate mounted Panel suite a two-row fixture of its own. The mounted test checks whether focus enters the visible Panel body on keyboard activation and stays outside on pointer activation, through both host placements. Ajv independently validated the fixture. The Panel suite passed all 27 tests in `20261228T093400207Z-77099-1heqai`.

A parsed import scan also exposed the missing requested-utility lifetime and browser library attachment fixtures. The two g1-m15 files matched their published byte sizes and SHA-256 digests and were restored. The requested utility tests and the saved runtime-key tests passed all 10 cases in `20261228T093716620Z-83880-1yr3g8`.

Restoring the library fixture let the mounted document routing suite expose a real lookup fault. A viewer with the same plugin and instance number could supply the editor's runtime key. The resolver now uses the shared exact plugin, app and instance predicate, retaining optional exact document matching. Save controls and the deferred export route supply that identity. The same three actual tests passed afterward and agreed with the independent SQLite owner and attachment queries, with 61 assertions. The six browser release entry points resolved through 2,081 live files.

The retained Flow graph reader, projection owner and schema, caller schema, site-grant reader and schema were restored with guarded writes against matching peer digests. The 10,422-file static import scan found one remaining absent file, the generated `flow_core.js` binding declared as output of the release's Flow WASM prerequisite.

Repository tool provisioning completed with exit zero in `20261228T091655553Z-37254-o7k4de`. The current-only graph doctor's separate Rust image check still reports a missing image. Dependency refresh is publishing scopes in `20261228T091601667Z-35209-yhq4q9`. The designated Pages folder still contains the December 25 receipt. The managed candidate and browser acceptance remain pending.
