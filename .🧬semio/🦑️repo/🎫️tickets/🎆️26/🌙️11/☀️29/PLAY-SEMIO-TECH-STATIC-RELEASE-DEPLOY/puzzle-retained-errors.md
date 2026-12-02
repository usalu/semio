# Puzzle Retained Compile Errors

The wnIx5nE Puzzle build reported five unresolved store::os_store::snapshot_read paths in the retained editor export and three Send errors from dyn OwnedSerializerJob. Shared source already fixes the export with a direct semio_os_kernel snapshot_read import and adds a compile-time Puzzle2dExportWork Send assertion. Shared OwnedSerializerJob adds the Send supertrait. The exact frozen-to-live changes in those two files are limited to these corrections.

The PuzzleOwnedJson implementation and JsonRoot Send + Sync bound are byte-identical across shared and frozen source. The stronger trait may expose other non-Send implementation fields, so source comparison does not establish a successful compile. No source was changed and no competing build was started.
