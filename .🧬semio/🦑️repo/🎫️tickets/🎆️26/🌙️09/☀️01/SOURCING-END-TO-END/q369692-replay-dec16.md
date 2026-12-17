# q369692 Replay Observation

For events in `.cache/b/r/m/u/x/q369692.jsonl` since 17:35:02 UTC through 17:42:06.435 UTC, there were 704 `hit`, 704 paired `broker-replay`, two `miss` and two `publish` events. All 704 hit `(crate,key)` pairs match a prior q369692 `publish` event. The misses were `wit_bindgen_rust_macro` and `semio_plugin_instance_dispatch`. The same window also has 20 `remote-miss`, 17 `script-miss` and 17 `script-publish`; these are separate categories, not extra local unit misses or hits.

The previously sampled kit mutations, animation editor, CAD IO and presentation IO keys have not yet appeared in this window. Owner PID 84976 had Cargo child 88059 during inspection. These counts are bounded time-and-lane observations, not a unique process-identity proof for every event; they do not prove that the four heavier units have replayed.
