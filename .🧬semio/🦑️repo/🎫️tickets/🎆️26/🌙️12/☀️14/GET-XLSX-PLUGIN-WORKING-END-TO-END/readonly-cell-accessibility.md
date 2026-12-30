# Physical addresses in read-only cells

The shared windowed grid now retains the authored label of a read-only cell as its accessibility description. The visible value stays in the text component. The XLSX viewer already generates each label from the physical row and column, including after hidden-axis compaction. The React text renderer generates a distinct description target per instance, so cells with the same retained node ID in different mounted documents keep their own descriptions.

The neutral `hidden-axis-viewer.json` fixture now includes the exact expected cell descriptions. The independent openpyxl oracle passed in `20261227T152154726Z-61825-5edhw3`. The real Text view and ARIA props passed the separate-root React Strict Mode test with the independent dom-accessibility-api in `20261227T152240045Z-68276-oauv1h`. The browser source closure passed 2,022 files and six entries with zero faults and unresolved imports in `20261227T152151692Z-61826-kn3ewu`.

The mounted Rust viewer law and the two-locale browser description assertions remain pending. The separate physical row-heading feature still needs the shared table contract described in [physical-row-header-contract.md](physical-row-header-contract.md).
