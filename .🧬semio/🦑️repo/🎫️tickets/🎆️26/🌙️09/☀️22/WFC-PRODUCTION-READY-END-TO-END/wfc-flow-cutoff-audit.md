# Flow I/O held-cut audit

In held cut `e0487d938ebe`, all ten Flow I/O child files exist and match their live counterparts by SHA-256. The apparent missing paths result from resolving nested inline Rust modules against the I/O root rather than composing their declared `📝️text`, `💾️binary` and `🪶️sqlite/📸️snapshot` directories. They are genuine production modules: the Flow document crate includes its VCS module, which includes this I/O owner unconditionally. No restoration is needed for these paths.

WFC's site declares Surface and Graph engines. The native browser-site tool planner selects exact producer identities present in held Vite inputs, so it does not select Flow simply because the Flow producer is registered. This inspection does not establish whether the host descriptor emitter's transitive Cargo graph needs Flow. No graph, build, browser or publication was run.
