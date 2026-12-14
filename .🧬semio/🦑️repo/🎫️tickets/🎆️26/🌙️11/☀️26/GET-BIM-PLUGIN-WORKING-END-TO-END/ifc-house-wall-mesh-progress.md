# House Wall Mesh Progress Correction

The zhi-wall-mesh-progress stage rebases the uncut wall mesh onto zhg-house-bcf-caps-and-opening-index, including its paid ring and cap retirement changes. Vertex and cap loading now charge work before one nested paid indexed read, then move the returned value into the owner's already-admitted fixed storage. Raw triangle and weld scan transitions charge work instead of charging the entire mesh owner as a retained copy on each turn. The retained output reads and owner retirement remain separately funded.

The staged House regression starts with a denied mesh read and then advances the entire mesh with one retained item per turn, while retaining the historical ten-point and sixteen-face checks. This test has not been run or compiled, so narrow-grant progress remains to be verified.

The zhg preimage includes the final opening-index source SHA-256 b58becc58641f25d1db606ee1e7b00aea55cb474230aa6cd321aaec9ab108366 and test SHA-256 d83cb910d5bba98a254b6e3af9a8bbb3ca659debccf12591155c844bd5ee832f, matching opening-index manifest 51bbf69c8342fef8e6bc63521be851d726b4e5cac677da267eaa347df2ba3011. The zhi updates manifest SHA-256 is c042119ac15af2f88b1fbdd994c2624a25601fc610f0ca7400a252d4cddf133c.
