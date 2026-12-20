# glTF Formats Package Recovery

Product capture `6693` failed Cargo preparation because the Process 3D I/O manifest selected the missing `semio-s-artifact-stdio-gltf-formats` package. Live and held `2d716a1cb904` lacked the directory. Authenticated g1-m13 listed the two-file package and supplied its exact manifest and source in run `20261220T162451784Z-4439-rwfnu8`. Live glTF workspace and glTF parent source matched that peer; existing definition and schema inputs were present. Other surveyed peers lacked the package.

Restored the exact peer package source SHA `a052cbd472ddb3ac7d89ed42c910b108e868c2dfb4c0328ba38af1560107eafe` and manifest SHA `e2073ba3a9f187ee9ee405ccc0967c85436ece9dec26df5ebc5910d78a3dc735`. The already-matching Process 3D manifest selected the package, while its source retained the old parent call; the single call was changed to the peer-authored `semio_s_artifact_stdio_gltf_formats::formats()`.

Independent Python TOML and JSON parsing confirmed package identity, workspace membership, inherited dependencies, library target and schema input validity in run `20261220T162611631Z-7391-b1qems`. No Rust build was started; successful compilation and product launch remain to be verified by the managed owner.
