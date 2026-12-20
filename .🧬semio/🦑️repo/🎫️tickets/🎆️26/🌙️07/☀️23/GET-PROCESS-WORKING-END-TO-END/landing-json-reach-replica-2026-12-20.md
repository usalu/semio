# Landing JSON reach replica audit

During this audit the missing `🏗️build/🚉️land/🧾️json-reach/🟦️.ts` appeared in the live tree with 5192 bytes SHA `87f7fc7005470ed20fb023991af31bf05182c5ead6f386de0f14a3dee2d5a546`. Peer m02 read `20261220T144236425Z-51468-b3pz8c` matches exactly; m21 read `20261220T144236434Z-51467-i0f6ya` differs at 2983 bytes SHA `1f81cb803d751319ba36efd5453526382ada4d13b5c7f3294c6b7c250d2f4b0d`. This is not peer consensus, so do not overwrite the arrived live file. Its three actual relative imports live-read, scan and resolver exist. The apparent `./x.json` is a documentation example.

`🚉️land/🔬️gates/🟦️.ts` statically imports its two functions and calls them in the dangling-import gate. Gates is used by landing command, flow, remote and tests. The reported snapshot consistency scan traversed this literal import; this is not evidence that ordinary playground runtime actually invokes a landing. No source was changed or build started.
