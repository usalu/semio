/** 🧱 Provides the exact IFC STEP bytes for the mounted slab check. */
export const ifcSlabPlacementV1 = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1');\nFILE_NAME('ifc-slab-placement.ifc','2026-01-01T00:00:00',('semio'),('semio'),'semio test','semio test','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCCARTESIANPOINT((0.,0.,0.));\n#2=IFCAXIS2PLACEMENT3D(#1,$,$);\n#3=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.000001,#2,$);\n#4=IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#3,$,.MODEL_VIEW.,$);\n#5=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#6=IFCUNITASSIGNMENT((#5));\n#7=IFCPROJECT('0000000000000000000001',$,'Slab placement',$,$,$,$,(#3),#6);\n#8=IFCLOCALPLACEMENT($,#2);\n#9=IFCBUILDING('0000000000000000000002',$,'Building',$,$,#8,$,$,.ELEMENT.,$,$,$);\n#10=IFCCARTESIANPOINT((0.,0.,3.));\n#11=IFCAXIS2PLACEMENT3D(#10,$,$);\n#12=IFCLOCALPLACEMENT(#8,#11);\n#13=IFCBUILDINGSTOREY('0000000000000000000003',$,'Datum',$,$,#12,$,$,.ELEMENT.,3.);\n#14=IFCRELAGGREGATES('0000000000000000000004',$,$,$,#7,(#9));\n#16=IFCLOCALPLACEMENT(#8,#2);\n#17=IFCBUILDINGSTOREY('0000000000000000000007',$,'Base',$,$,#16,$,$,.ELEMENT.,0.);\n#15=IFCRELAGGREGATES('0000000000000000000005',$,$,$,#9,(#17,#13));\n#20=IFCDIRECTION((0.,0.,1.));\n#21=IFCDIRECTION((0.,1.,0.));\n#22=IFCDIRECTION((0.,1.));\n#23=IFCDIRECTION((0.,0.,-2.));\n#24=IFCDIRECTION((0.,0.,3.));\n#30=IFCCARTESIANPOINT((0.5,-0.1));\n#31=IFCAXIS2PLACEMENT2D(#30,$);\n#32=IFCRECTANGLEPROFILEDEF(.AREA.,$,#31,2.,1.);\n#33=IFCCARTESIANPOINT((1.,0.5,0.15));\n#34=IFCAXIS2PLACEMENT3D(#33,#20,#21);\n#35=IFCEXTRUDEDAREASOLID(#32,#34,#23,0.2);\n#36=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#35));\n#37=IFCPRODUCTDEFINITIONSHAPE($,$,(#36));\n#38=IFCCARTESIANPOINT((5.,-2.,0.05));\n#39=IFCAXIS2PLACEMENT3D(#38,#20,#21);\n#40=IFCLOCALPLACEMENT(#12,#39);\n#41=IFCSLAB('0000000000000000000011',$,'Downward slab',$,$,#40,#37,$,.FLOOR.);\n#50=IFCCARTESIANPOINT((0.25,0.5));\n#51=IFCAXIS2PLACEMENT2D(#50,#22);\n#52=IFCRECTANGLEPROFILEDEF(.AREA.,$,#51,2.4,0.8);\n#53=IFCCARTESIANPOINT((0.5,-0.25,0.05));\n#54=IFCAXIS2PLACEMENT3D(#53,$,$);\n#55=IFCEXTRUDEDAREASOLID(#52,#54,#24,0.25);\n#56=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#55));\n#57=IFCPRODUCTDEFINITIONSHAPE($,$,(#56));\n#58=IFCCARTESIANPOINT((-4.,6.,0.1));\n#59=IFCAXIS2PLACEMENT3D(#58,$,$);\n#60=IFCLOCALPLACEMENT(#12,#59);\n#61=IFCSLAB('0000000000000000000012',$,'Upward slab',$,$,#60,#57,$,.FLOOR.);\n#71=IFCSLABTYPE('0000000000000000000020',$,'Ordinary slab type',$,$,$,$,$,$,.FLOOR.);\n#72=IFCRELDEFINESBYTYPE('0000000000000000000021',$,$,$,(#41),#71);\n#70=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000006',$,$,$,(#41,#61),#13);\nENDSEC;\nEND-ISO-10303-21;\n";

/** 📐 Records world-space bounds independently of any imported model. */
export const ifcSlabPlacementExpectedV1 = {
  "version": 1,
  "units": "metres",
  "storeyElevation": 3,
  "slabs": [
    {
      "guid": "0000000000000000000011",
      "name": "Downward slab",
      "bounds": [
        [
          3,
          5
        ],
        [
          -1.4,
          -0.4
        ],
        [
          3,
          3.2
        ]
      ],
      "ifcTypeGuid": "0000000000000000000020",
      "ifcTypeName": "Ordinary slab type"
    },
    {
      "guid": "0000000000000000000012",
      "name": "Upward slab",
      "bounds": [
        [
          -3.65,
          -2.85
        ],
        [
          5.05,
          7.45
        ],
        [
          3.15,
          3.4
        ]
      ]
    }
  ]
} as const;
