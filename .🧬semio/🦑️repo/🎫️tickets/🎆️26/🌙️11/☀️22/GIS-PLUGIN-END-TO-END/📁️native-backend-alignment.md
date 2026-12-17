# Native Backend Alignment

The built-in composition imported and registered the undeclared mounted-image operations, and the image module separately imported its geometry registration. Both registrations rejected the current directory-only schema at module load. Removed these two obsolete imports and the mounted-image composition list entry. The existing directory-partition adapter owns its geometry and fixed-storage operations, including custody and containment.

A direct live import selected directory-partition and resolved its operations for macOS, Linux, and Windows. An attempted mounted-image registration remained rejected by the closed declaration check.
