# Hub CAD Lock Recovery

The held `41bd9d10a106` Hub lock differed from live in exactly the CAD IO dependency row and one new path package, `semio-s-artifact-cad-cad-spatial-archive`; no package version or registry pin differed. The live and held manifests for both CAD IO and the new spatial owner were byte-identical. CAD IO declares the spatial owner, while native decode, JSON receiving and composition emission are direct dependencies of the spatial owner instead of CAD IO.

After rereading the live lock and both manifests, only these two package rows were synchronized. The resulting live lock SHA-256 `968062b9315c690fbbc36e2d9bb47a3c9b76d06229e92ce939bb1fc47fbaa2af` matches the held lock. `repo limits 🌎️hub/Cargo.toml` passed with no findings. No held file or compiler job was changed.
