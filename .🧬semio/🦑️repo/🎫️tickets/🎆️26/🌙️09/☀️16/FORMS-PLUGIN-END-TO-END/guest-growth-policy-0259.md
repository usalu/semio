# Guest growth policy at 02:59

The active guest advanced from 80 units at 17 minutes to 85 at 17.5 minutes (20261228T025830429Z-54005-ad2upu; 20261228T025918680Z-57406-uodxyn). Its repeated small growth waits are consistent with the declared per-unit overhead path: a unit that fits the parent grant alone but not beside the driver asks for growth for up to 30 seconds, then may run alone. The separate width-growth path remembers denial for 15 seconds; that is not the observed overhead fallback (20261228T025846200Z-55087-x3r9px; 20261228T025912090Z-56899-1xgg2j).

The supported capacity CLI exposes status and new command admission, not a way to resize or coalesce a live grant. Progress is slow but these observations do not prove a deadlock or permanent no-progress defect. No safe live control or source change was established; no process or policy was altered.
