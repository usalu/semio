# Navbar Example Picker

The example picker now renders its framed combobox directly in the shared-border row. The padded wrapper left a gutter on both sides, and the hidden `Label` component contributed a separate property-row box. The combobox carries the localized accessible name and the caller's control ID.

In the navbar, the control sizes to its contents up to 12 rem and can shrink. The shell's spacer takes up surplus width. Outside the navbar, the control fills its available width up to its existing maximum.

The picker suite passed all nine cases through `repo test-file`. Its JSON fixture and schema cover border ownership and the number of cells, verified by parsing React markup with jsdom. The existing browser-independent tests also verify localized names and the rendered selected value in English and German.
