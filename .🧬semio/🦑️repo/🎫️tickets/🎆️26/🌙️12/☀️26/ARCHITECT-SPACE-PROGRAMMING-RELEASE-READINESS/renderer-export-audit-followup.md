# Renderer named-export preflight

Read-only scan 20261228T143712391Z-94685-xk7a0q and direct owner inspection 20261228T143723735Z-95244-soslhh found current missing exports:

- ShellHost/host-effects/document-load-effects imports keepByteFileV1 from ShellHelpers/byte-file-import.
- ShellHost/shell-actions/input-funnel imports holdDroppedPickV1 and picksDroppedFileV1 from ShellHelpers/file-drop-port.
- World3dHost/pointer-and-drop/handle-pointer-up imports celebrateWorldInstances from World3dHost/mesh-render/instance-celebration.

The scan also reported destructured declarations and external reexports, which are not evidence of missing symbols; the four names above were checked against their actual owners. No production source changed.
