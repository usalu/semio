# Media Bridge Restoration

The managed native build reported missing drawing and SVG symbols in the media bridge. The drawing implementation and format constants already exist in the format bridge; obsolete copies had reappeared in the media bridge after the earlier split. Removed those copies and restored image-only registration of the image subset, image import/export conversions and PNG. The format bridge now calls that public image registration before its own drawing registration. The shared IO key helper is public for the format bridge.

The existing managed native build is the regression check and failed before this edit; a retest is pending. No new dependencies were introduced.
