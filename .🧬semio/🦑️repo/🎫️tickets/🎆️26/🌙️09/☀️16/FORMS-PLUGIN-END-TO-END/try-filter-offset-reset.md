# Try choice filter and page offset

The retained `setTryValue` facet event now removes the question's private `offset` in the same `set_view` object write when a single- or multi-choice filter changes. An absent prior filter is treated as empty, so an initial empty event or a duplicate query preserves paging. The same operation leaves answer values, other facets, and other questions untouched; capacity validation still happens on the complete next state.

The language-neutral fixture exercises the event sequence, absent and repeated filters, nonempty changes and clearing, answers, a second question and a second facet. The Rust regression passes each event through the actual `apply_single` retained command path, but native execution remains gated. The independent fast-json-patch fixture oracle demonstrated the old transition fails and the new transition passes (run 20261226T212441195Z-21978-wed1fq); this is not a Rust renderer or browser run.

## Default filter storage

Try reads an absent filter as an empty string. The atomic choice-filter write now removes the filter facet when cleared; if it was the last facet, the per-question view entry is removed. Changed filters still reset the offset, and an empty duplicate preserves existing offset and other facets. The shared fixture now also checks the empty-entry case and preservation of another question and answers. A bounded source-guarded fast-json-patch model failed on the old storage behavior (20261226T213446858Z-12835-icl0ad) and passed afterward (20261226T213502688Z-20378-dpf7l2). The native `apply_single` test remains unrun.
