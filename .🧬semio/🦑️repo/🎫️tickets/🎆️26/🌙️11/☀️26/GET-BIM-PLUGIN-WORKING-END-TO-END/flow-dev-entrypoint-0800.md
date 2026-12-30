# Flow dev Script entrypoint

The Flow dev Script unconditionally received an existing process invocation, so direct `repo <script> source-check` refused and importing the owner executed it. It now follows the canonical OS dev pattern: only the main module runs, and `receiveOrOpenScriptProcessInvocationV1` forwards an existing parent envelope or opens an owned root invocation.

After admission the existing ownership check revealed its fixture was addressed from the wrong directory. The test now reads the existing `🧪️tests/🧫️fixtures/🔣️.json`. Direct source-check passed all 14 native law names; the light repo route also passed (receipt `20261227T080022589Z-35541-y00y6s`). Import without execution passed (receipt `20261227T075940025Z-33338-f7ne6t`). The shared forwarding implementation was inspected; parent-envelope inheritance was not separately exercised by this light test.
