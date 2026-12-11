# Exact IFC4 Retained String Differences

## 🏢️entities/04 · IFCMIRROREDPROFILEDEF · string 28

Metadata / IFCP:

```json
"IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\nIfcCartesianTransformationOperator(\n    -- Axis1\n    IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\n    IfcDirection([-1., 0.]),\n    -- Axis2\n    IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\n    IfcDirection([ 0., 1.]),\n    -- LocalOrigin\n    IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\n    IfcPoint() || IfcCartesianPoint([0., 0.]),\n    -- Scale\n    1.) ||\nIfcCartesianTransformationOperator2D()"
```

Constructor:

```json
"IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\nIfcCartesianTransformationOperator(\n            \n    IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\n    IfcDirection([-1., 0.]),\n            \n    IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\n    IfcDirection([ 0., 1.]),\n                  \n    IfcRepresentationItem() || IfcGeometricRepresentationItem() ||\n    IfcPoint() || IfcCartesianPoint([0., 0.]),\n            \n    1.) ||\nIfcCartesianTransformationOperator2D()"
```

## ⚙️functions/00 · IFCCONSTRAINTSPARAMBSPLINE · string 1

Metadata / IFCP:

```json
"( Degree, UpKnots, UpCp : INTEGER;\n  KnotMult : LIST OF INTEGER;\n  Knots : LIST OF IfcParameterValue ) \n: BOOLEAN;\n\n\n  LOCAL\n    Result : BOOLEAN := TRUE;\n    K, Sum : INTEGER;\n  END_LOCAL;\n\n  \n  Sum := KnotMult[1];\n  REPEAT i := 2 TO UpKnots;\n    Sum := Sum + KnotMult[i];\n  END_REPEAT;\n\n  \n  IF (Degree < 1) OR (UpKnots < 2) OR (UpCp < Degree) OR\n    (Sum <> (Degree + UpCp + 2)) THEN\n    Result := FALSE;\n    RETURN(Result);\n  END_IF;\n\n  K := KnotMult[1];\n  IF (K < 1) OR (K > Degree + 1) THEN\n    Result := FALSE;\n    RETURN(Result);\n  END_IF;\n\n  REPEAT i := 2 TO UpKnots;\n    IF (KnotMult[i] < 1) OR (Knots[i] <= Knots[i-1]) THEN\n      Result := FALSE;\n      RETURN(Result);\n    END_IF;\n    K := KnotMult[i];\n    IF (i < UpKnots) AND (K > Degree) THEN\n      Result := FALSE;\n      RETURN(Result);\n    END_IF;\n    IF (i = UpKnots) AND (K > Degree + 1) THEN\n      Result := FALSE;\n      RETURN(Result);\n    END_IF;\n  END_REPEAT;\n\n  RETURN(result);"
```

Constructor:

```json
"( Degree, UpKnots, UpCp : INTEGER;\n  KnotMult : LIST OF INTEGER;\n  Knots : LIST OF IfcParameterValue ) \n: BOOLEAN;\n\n\n  LOCAL\n    Result : BOOLEAN := TRUE;\n    K, Sum : INTEGER;\n  END_LOCAL;\n\n                                        \n  Sum := KnotMult[1];\n  REPEAT i := 2 TO UpKnots;\n    Sum := Sum + KnotMult[i];\n  END_REPEAT;\n\n                                                              \n  IF (Degree < 1) OR (UpKnots < 2) OR (UpCp < Degree) OR\n    (Sum <> (Degree + UpCp + 2)) THEN\n    Result := FALSE;\n    RETURN(Result);\n  END_IF;\n\n  K := KnotMult[1];\n  IF (K < 1) OR (K > Degree + 1) THEN\n    Result := FALSE;\n    RETURN(Result);\n  END_IF;\n\n  REPEAT i := 2 TO UpKnots;\n    IF (KnotMult[i] < 1) OR (Knots[i] <= Knots[i-1]) THEN\n      Result := FALSE;\n      RETURN(Result);\n    END_IF;\n    K := KnotMult[i];\n    IF (i < UpKnots) AND (K > Degree) THEN\n      Result := FALSE;\n      RETURN(Result);\n    END_IF;\n    IF (i = UpKnots) AND (K > Degree + 1) THEN\n      Result := FALSE;\n      RETURN(Result);\n    END_IF;\n  END_REPEAT;\n\n  RETURN(result);"
```

## ⚙️functions/00 · IFCGETBASISSURFACE · string 1

Metadata / IFCP:

```json
"(C : IfcCurveOnSurface) : SET[0:2] OF IfcSurface;\n\n  LOCAL\n    Surfs : SET[0:2] OF IfcSurface;\n    N : INTEGER;\n  END_LOCAL;\n\n  Surfs := [];\n  IF 'IFC4.IFCPCURVE' IN TYPEOF (C) THEN\n    Surfs := [C\\IfcPCurve.BasisSurface];\n  ELSE\n    IF 'IFC4.IFCSURFACECURVE' IN TYPEOF (C) THEN\n      N := SIZEOF(C\\IfcSurfaceCurve.AssociatedGeometry);\n      REPEAT i := 1 TO N;\n      Surfs := Surfs + IfcAssociatedSurface(C\\IfcSurfaceCurve.AssociatedGeometry[i]);\n      END_REPEAT;\n    END_IF;\n  END_IF;\n  IF 'IFC4.IFCCOMPOSITECURVEONSURFACE' IN TYPEOF (C) THEN\n\n    \n\n    N := SIZEOF(C\\IfcCompositeCurve.Segments);\n    Surfs := IfcGetBasisSurface(C\\IfcCompositeCurve.Segments[1].ParentCurve);\n    IF N > 1 THEN\n      REPEAT i := 2 TO N;\n        Surfs := Surfs * IfcGetBasisSurface(C\\IfcCompositeCurve.Segments[1].ParentCurve);\n      END_REPEAT;\n    END_IF;\n  END_IF;\n  RETURN(Surfs);"
```

Constructor:

```json
"(C : IfcCurveOnSurface) : SET[0:2] OF IfcSurface;\n\n  LOCAL\n    Surfs : SET[0:2] OF IfcSurface;\n    N : INTEGER;\n  END_LOCAL;\n\n  Surfs := [];\n  IF 'IFC4.IFCPCURVE' IN TYPEOF (C) THEN\n    Surfs := [C\\IfcPCurve.BasisSurface];\n  ELSE\n    IF 'IFC4.IFCSURFACECURVE' IN TYPEOF (C) THEN\n      N := SIZEOF(C\\IfcSurfaceCurve.AssociatedGeometry);\n      REPEAT i := 1 TO N;\n      Surfs := Surfs + IfcAssociatedSurface(C\\IfcSurfaceCurve.AssociatedGeometry[i]);\n      END_REPEAT;\n    END_IF;\n  END_IF;\n  IF 'IFC4.IFCCOMPOSITECURVEONSURFACE' IN TYPEOF (C) THEN\n\n                                                                                                                         \n\n    N := SIZEOF(C\\IfcCompositeCurve.Segments);\n    Surfs := IfcGetBasisSurface(C\\IfcCompositeCurve.Segments[1].ParentCurve);\n    IF N > 1 THEN\n      REPEAT i := 2 TO N;\n        Surfs := Surfs * IfcGetBasisSurface(C\\IfcCompositeCurve.Segments[1].ParentCurve);\n      END_REPEAT;\n    END_IF;\n  END_IF;\n  RETURN(Surfs);"
```

## ⚙️functions/00 · IFCMAKEARRAYOFARRAY · string 1

Metadata / IFCP:

```json
"(Lis : LIST[1:?] OF LIST [1:?] OF GENERIC : T;\n Low1, U1, Low2, U2 : INTEGER):\nARRAY [Low1:U1] OF ARRAY [Low2:U2] OF GENERIC : T;\n\n  LOCAL\n    Res : ARRAY[Low1:U1] OF ARRAY [Low2:U2] OF GENERIC : T;\n  END_LOCAL;\n\n  \n  IF (U1-Low1+1) <> SIZEOF(Lis) THEN\n    RETURN (?);\n  END_IF;\n  IF (U2 - Low2 + 1 ) <> SIZEOF(Lis[1]) THEN\n    RETURN (?) ;\n  END_IF;\n\n  \n  Res := [IfcListToArray(Lis[1], Low2, U2) : (U1-Low1 + 1)];\n  REPEAT i := 2 TO HIINDEX(Lis);\n    IF (U2-Low2+1) <> SIZEOF(Lis[i]) THEN\n      RETURN (?);\n    END_IF;\n    Res[Low1+i-1] := IfcListToArray(Lis[i], Low2, U2);\n  END_REPEAT;\n  RETURN (Res);"
```

Constructor:

```json
"(Lis : LIST[1:?] OF LIST [1:?] OF GENERIC : T;\n Low1, U1, Low2, U2 : INTEGER):\nARRAY [Low1:U1] OF ARRAY [Low2:U2] OF GENERIC : T;\n\n  LOCAL\n    Res : ARRAY[Low1:U1] OF ARRAY [Low2:U2] OF GENERIC : T;\n  END_LOCAL;\n\n                                              \n  IF (U1-Low1+1) <> SIZEOF(Lis) THEN\n    RETURN (?);\n  END_IF;\n  IF (U2 - Low2 + 1 ) <> SIZEOF(Lis[1]) THEN\n    RETURN (?) ;\n  END_IF;\n\n                                              \n  Res := [IfcListToArray(Lis[1], Low2, U2) : (U1-Low1 + 1)];\n  REPEAT i := 2 TO HIINDEX(Lis);\n    IF (U2-Low2+1) <> SIZEOF(Lis[i]) THEN\n      RETURN (?);\n    END_IF;\n    Res[Low1+i-1] := IfcListToArray(Lis[i], Low2, U2);\n  END_REPEAT;\n  RETURN (Res);"
```
