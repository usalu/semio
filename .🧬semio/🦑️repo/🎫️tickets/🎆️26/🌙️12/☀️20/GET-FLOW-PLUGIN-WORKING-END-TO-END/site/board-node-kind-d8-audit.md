# Board node-kind schema on d8

The three WASIP2 field errors on cut `64a6552eba3b` are stale for cut `d8cde7a10afc02a389bf19f9b2678177370ac3966023bd3f092a0fa560c23193`. In d8 and live source, the engine `NodeKindDef` declares optional radius, width and height; the normal-scene constructor initializes all three from finite positive authored values. Missing dimensions resolve to the brush size multiplied by node scale, with circle diameter derived from its radius.

The engine source is byte-identical across d8 and live, SHA-256 `2cbbc2a3d507c4d569bb8918766c795766389d1849b704c80471538990e45318`; the scene source is also identical, SHA-256 `700194b6633da69bcd606abeae81d88bc9e6a644ed089e2b9e03f423131fedd8`. A source scan of OS modules found no other `NodeKindDef` constructor. No production edit or compiler run was required.
