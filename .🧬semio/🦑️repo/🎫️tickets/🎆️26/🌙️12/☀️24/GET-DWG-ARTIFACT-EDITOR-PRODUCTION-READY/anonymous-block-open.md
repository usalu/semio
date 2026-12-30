# Anonymous block lookup during DWG open

The full-fidelity native reader now indexes BLOCK owners, header candidates, and first control-table slots once. It restores an anonymous name only when the marker points to one header, the owner agrees when present, and the decimal suffix is a valid matching slot. An overflowing numeric string is refused even when the file has no registered slot. This replaces repeated linear scans across the object table per name. The SVG and editor rendering paths still consume the same native snapshot.

Nine neutral fixture cases agree with SQLite in run 20261227T012837851Z-11528-5gnq5o. The two Rust sources parsed successfully in run 20261227T012906724Z-14364-ls9ch5. The focused Rust test is queued in session 72435. Large-file open still needs format-owned bounded steps and the existing framework cancellation route.
