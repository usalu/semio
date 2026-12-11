# CAD held descriptor emitter pin

The recent immutable prototype Darwin publication is `.cache/b/p/m/ep/darwin/37d728c1aa531dd47ecdfa8d8764b0740633562121bcdfe3957c567fa1f1a6bd`. Direct SHA-256 of its actual binary, compilation receipt and index yields, in CLI pin order:

`773ea579b1ab8f70e7fa195f01a5321043abdb9703e59f2d55e01e9f91164ba0:5d50fd24dc9a56ae1c7baaf3a000baa8c0df85b0a93b26efda758de56c09b6ce:ae4511e1d7fe53f69e1a288b6a8e8da9af9efe28f68ce45593dc3b74b6adf8cc`

The receipt records `cwd` and descriptor manifest under the managed `bd2cf1288883` source root and a prototype semio-plugin-describe build. Recomputing the canonical pin key from version, mode, platform and these three digests yields the actual directory name. This is measured publication evidence, not a fresh full receipt/blob validation.

The current playground request schema permits `--published-emitter` plus `--source-cut` only for generation3d, raster and stdio-xlsx, not CAD. There is therefore no currently supported CAD held-cut retry using this pin via that flag. Its producer originally rechecked captured source and Cargo observations against the held root before pinning. Any future supported reuse must prove exact retained cut and invocation, validate the artifact reader and binary/receipt/index and all required source/extern provenance, and retain the normal cut-qualified activation checks. No process or product was changed.
