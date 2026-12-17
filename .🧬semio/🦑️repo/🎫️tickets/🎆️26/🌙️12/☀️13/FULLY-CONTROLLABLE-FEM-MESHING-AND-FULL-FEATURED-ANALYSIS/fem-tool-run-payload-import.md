# FEM ToolRun Payload Import

The FEM analysis observer now calls `advance_original_tick_payload` and `close_original_tick_payload` through the public `semio_plugin_tool_run::original_tick_payload` module. The root aliases are intentionally test-only. This preserves the existing exact writer, cursor and preadmitted payload, including the funded finite close. Rustfmt parsed the observer; the integrated build remains pending.
