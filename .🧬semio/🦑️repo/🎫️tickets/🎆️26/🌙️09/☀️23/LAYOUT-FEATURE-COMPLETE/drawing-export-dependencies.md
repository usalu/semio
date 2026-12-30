# Drawing export DWG dependencies

The drawing-export serializer directly imports the DWG logical object and entity crates, but its package manifest lacked both dependencies in the captured Layout release source. Added the two path dependencies, resolving each path and checking the target manifest package name. The Layout artifact Cargo.lock package block now includes the same two edges already present in the root and semio lockfiles. No compilation was run; the release build verifies integration.
