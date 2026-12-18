# Held Runtime Launch Extraction

The existing bound-clone wrapper now delegates physical snapshot verification, overlay materialization, inode checks, bounded channel handshake, stream forwarding and child settlement to a private helper in the same module. The helper accepts only the existing issued Held scope. The wrapper retains exact invocation, control, root and argument checks. The handshake now explicitly refuses a lost or replaced scope. No generic launch API, protocol or CLI selector was added.

The pinned Bun bootstrap suite passed 8 tests and 35 assertions. The new focused test confirms a distinct issued invocation without a held scope cannot launch; existing portable frame and physical snapshot cases also pass. This does not constitute a real child launch or an MCP route test. No native build was started.
