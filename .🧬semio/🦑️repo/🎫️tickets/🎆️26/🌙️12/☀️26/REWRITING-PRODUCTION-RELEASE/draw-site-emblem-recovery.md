# Draw site emblem recovery

Live preflight `20261228T072933060Z-72568-yot6l2` reported the missing Draw site emblem referenced as both icon and editor picture. The site descriptor and asset did not exist in retained cut 3f7b.

Authenticated fleet mesh reads from g1-m01, g1-m02 and g1-m16 independently returned the same 735-byte asset, SHA-256 `5f81d071c41c711810d4dbf38bbb3c9ea4c8325820560074545524fcda1d775a`; g1-m18 reported the asset missing. All four peers returned the same 579-byte site descriptor as live, SHA-256 `b085481e81d9d96a4fe7b423ba3688906e86efde0d7a08d904429b0528e95f8c`. Peer runs include `20261228T072951920Z-76694-x19rz6`, `20261228T072955556Z-77492-zsb3w3`, `20261228T072957672Z-77957-pafl12` and `20261228T072959690Z-78336-rkoqdy`.

Rechecked the live descriptor digest and created the matching peer bytes exclusively, without replacing an existing file. The actual live contribution and site preflight then passed 29 contributions, 16 site descriptors and 38 resolved asset references with zero errors (`20261228T073023471Z-83279-1ur5my`). No release build was run.
