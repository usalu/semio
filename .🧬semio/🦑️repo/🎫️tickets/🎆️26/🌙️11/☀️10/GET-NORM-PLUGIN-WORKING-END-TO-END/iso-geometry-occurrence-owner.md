# ISO Geometry Occurrence Owner

Base source 9619d8970210bbe1a06d37d72b4391e1acbc88852dac9f46b717acd76cc2fe0b failed E0432 because the Part 5 report imported a missing count_shape_occurrences from the existing geometry model. This count reports primitive occurrences only and expressly does not establish Type 5 recognition.

The existing visit_shape owner already provides ordered reference expansion, cycle detection, work budgeting and progress cancellation. The new count uses that owner, increments only primitive nodes, and preserves its typed refusals. Native tests cover repeated references, missing object and shape, cyclic reference, work limit, and cancellation.

SQLite independent primitive-count vectors passed while the missing owner law failed in 20261221T043610838Z-62944-wc18ra; the same oracle and owner law passed 20261221T043651775Z-65168-ehlfxr. Pinned rustfmt parsed the resulting source in 20261221T043651776Z-65167-r9thvk. Native and WASI checks remain pending.

Base successor 73258 sealed 0f69aa7494118ad998a39ca11a2016a45a13d38e1738dc9755dd85e5b78071ba; physical verification 20261221T050337329Z-57293-cc4hjf confirms the ISO and VDI repairs. Its actual artifact build and Describe are pending. Optional repo cargo check against the retained manifest entered a different machine-state store and registry preparation, so its exact coordinator was interrupted before compilation and exited 130 (20261221T050420094Z-59483-hiisnq). The genuine issued-store Base run was preserved.
