# Graph Reset Crate Root

The manifest declares the native graph reset command as an independent crate, but its source imported its former parent module. It also exposed `with_store` only within the crate even though the native graph publisher calls it from another crate. The existing manifest already declares the launcher context dependency.

The coherent sources from g1-m02 and g1-m21 agree byte for byte. Restoring their two source changes imports the launcher context directly and exposes `with_store` for the existing publisher. The resulting source SHA-256 is `92bf3d0c268e9981a4ae5ae797ba3105ebdaac039e806dfdff4e6740b8ca6228`; the two peer reads are `20261220T160700127Z-59944-rhgpbw` and `20261220T160700134Z-59943-suai1e`. The manifest and declared dependency paths were checked locally. No manifest or lock changed. A native compile remains for the governed build when available.
