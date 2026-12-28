# Material preview binding allocation

Scene assembly previously allocated an intermediate binding Vec for each material evaluation, including each primitive and variant. The five core texture slots and twelve declared extension slots have a fixed upper bound, so the intermediate collection now uses a 17-slot stack array; insertion order and existing texture selection and diagnostics remain unchanged. Output texture storage is unaffected.

A Node-generated neutral order fixture exercises empty, partial and all-slot masks. Authored Rust tests exercise the slot collection and an actual parsed material containing every binding, comparing its render order against that independent fixture. Node fixture generation and Rust syntax parsing passed; native tests were not run. No KTX2/Basis or DDS source selection was enabled because renderer support was not established.
