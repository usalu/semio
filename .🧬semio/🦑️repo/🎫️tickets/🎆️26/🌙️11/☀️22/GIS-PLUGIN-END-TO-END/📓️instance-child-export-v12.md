# Instance Child Export in Map v12

The v12 build could not resolve `semio_plugin_instance_children::children_query_frame::OwnedChildQueryFrame`. A later inspection of `/Users/ueli/.l/3f08/s/repo-2/` found a new composer import with an older child root and manifest and no query-frame file. That inspection happened while a subsequent capture was refreshing the reused lane: the v12 receipt had already been replaced. It therefore cannot establish exactly what v12 read.

The live child manifest sets `[lib] path = "../../🦀️.rs"`; that path resolves to the 1,461-byte live child root, which publicly declares `children_query_frame`. The live module defines `OwnedChildQueryFrame` publicly and the live manifest declares its surface dependency. Other agents subsequently added root-read and paged-query modules to the same live package. Generation 161, acquired by a fresh full listing, contains the live export and awaits coordinated build verification.
