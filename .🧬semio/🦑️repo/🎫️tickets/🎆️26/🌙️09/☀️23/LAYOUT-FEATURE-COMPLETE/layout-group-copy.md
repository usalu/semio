# Group lookup for paste and duplicate selection

The same model function is used by the clipboard and Duplicate Selection. It now indexes group parents, direct frame membership, and old-to-new frame IDs before checking group completeness. It retains complete nested groups in deepest-first order, keeps authored frame order within each group, and retains the original order of equal-depth groups.

Four fixtures cover complete nested groups, partial selection, parent groups without direct frames and no copied frames. A fifth case creates 192 groups and 192 frames. A recursive SQLite query independently checks descendant membership, completeness, and output order. The same fixture is registered for the model's Rust tests.

- Red `20261228T100821832Z-97640-5ubk60` matched the expected groups and read frame IDs 36,864 times in the wide-page case.
- Green `20261228T100903357Z-99289-swrt5o` matched all five cases and read those frame IDs 384 times.

The mounted model suite remains pending. The active Pages proof predates this live source change.
