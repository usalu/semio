# Office and edited Demo IFC checks under Python optimization

The runner inherits Python environment variables, including `PYTHONOPTIMIZE`. Python removes assert statements under optimization. The independent IFC oracle previously used assertions for IFC schema, project identity, and wall, slab and floor counts; an incorrect Office or edited Demo export could therefore pass those checks in optimized Python. The oracle now uses unconditional exceptions for those same requirements.

An independently constructed IfcOpenShell IFC4 fixture for Office and edited Demo is driven through the actual repo-owned Python command with `-O`. Valid inputs pass; wrong project names and missing walls fail for both; missing Office floor and slab also fail. Red run `20261211T005123504Z-96369-xqice5` reproduced the false success. Green run `20261211T005214547Z-97227-ue5paj` passed. This is a focused synthetic regression, not browser acceptance or a new product export. No publisher, browser or native build was launched.

## SHA-256

- `bim-ifc-oracle.py`: `111a77fd21f5b3c7f3a3e207d768e4029c4a0ab19ff0699272a1ff240e3a9785`
- `bim-ifc-oracle-optimization-test.py`: `aaa10ceb24682f22bd1659a94c567518941080967fa48ea77a080c72352bd4e8`
- `bim-ifc-optimization.vectors.json`: `92ab7170a2046b29cd579ffd7a8000c78e6e7ea44bdba743b617964ae42dda1c`
