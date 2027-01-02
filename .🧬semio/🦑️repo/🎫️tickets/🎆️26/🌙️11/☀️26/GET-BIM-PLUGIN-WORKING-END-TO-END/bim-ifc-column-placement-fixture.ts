export const ifcColumnPlacementV1 = "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1');\nFILE_NAME('ifc-column-placement.ifc','2026-01-01T00:00:00',('semio'),('semio'),'semio test','semio test','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n#1=IFCCARTESIANPOINT((0.,0.,0.));\n#2=IFCAXIS2PLACEMENT3D(#1,$,$);\n#3=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.000001,#2,$);\n#4=IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#3,$,.MODEL_VIEW.,$);\n#5=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);\n#6=IFCUNITASSIGNMENT((#5));\n#7=IFCPROJECT('0000000000000000000001',$,'Column placement',$,$,$,$,(#3),#6);\n#8=IFCLOCALPLACEMENT($,#2);\n#9=IFCBUILDING('0000000000000000000002',$,'Building',$,$,#8,$,$,.ELEMENT.,$,$,$);\n#10=IFCLOCALPLACEMENT(#8,#2);\n#11=IFCBUILDINGSTOREY('0000000000000000000003',$,'Ground',$,$,#10,$,$,.ELEMENT.,0.);\n#12=IFCRELAGGREGATES('0000000000000000000004',$,$,$,#7,(#9));\n#13=IFCRELAGGREGATES('0000000000000000000005',$,$,$,#9,(#11));\n#20=IFCDIRECTION((0.,0.,1.));\n#21=IFCDIRECTION((0.,1.,0.));\n#22=IFCDIRECTION((0.,1.));\n#23=IFCCARTESIANPOINT((0.3,0.4));\n#24=IFCAXIS2PLACEMENT2D(#23,#22);\n#25=IFCRECTANGLEPROFILEDEF(.AREA.,$,#24,0.4,0.8);\n#26=IFCCARTESIANPOINT((2.,1.,0.5));\n#27=IFCAXIS2PLACEMENT3D(#26,#20,#21);\n#28=IFCEXTRUDEDAREASOLID(#25,#27,#20,3.2);\n#29=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#28));\n#30=IFCPRODUCTDEFINITIONSHAPE($,$,(#29));\n#300=IFCCARTESIANPOINT((1.,0.,0.125));\n#301=IFCAXIS2PLACEMENT3D(#300,#20,#21);\n#310=IFCLOCALPLACEMENT(#10,#301);\n#311=IFCLOCALPLACEMENT(#310,#301);\n#312=IFCLOCALPLACEMENT(#311,#301);\n#313=IFCLOCALPLACEMENT(#312,#301);\n#314=IFCLOCALPLACEMENT(#313,#301);\n#315=IFCLOCALPLACEMENT(#314,#301);\n#316=IFCLOCALPLACEMENT(#315,#301);\n#317=IFCLOCALPLACEMENT(#316,#301);\n#318=IFCLOCALPLACEMENT(#317,#301);\n#319=IFCLOCALPLACEMENT(#318,#301);\n#320=IFCLOCALPLACEMENT(#319,#301);\n#321=IFCLOCALPLACEMENT(#320,#301);\n#322=IFCLOCALPLACEMENT(#321,#301);\n#323=IFCLOCALPLACEMENT(#322,#301);\n#324=IFCLOCALPLACEMENT(#323,#301);\n#325=IFCLOCALPLACEMENT(#324,#301);\n#326=IFCLOCALPLACEMENT(#325,#301);\n#327=IFCLOCALPLACEMENT(#326,#301);\n#328=IFCLOCALPLACEMENT(#327,#301);\n#329=IFCLOCALPLACEMENT(#328,#301);\n#330=IFCLOCALPLACEMENT(#329,#301);\n#331=IFCLOCALPLACEMENT(#330,#301);\n#332=IFCLOCALPLACEMENT(#331,#301);\n#333=IFCLOCALPLACEMENT(#332,#301);\n#334=IFCLOCALPLACEMENT(#333,#301);\n#335=IFCLOCALPLACEMENT(#334,#301);\n#336=IFCLOCALPLACEMENT(#335,#301);\n#337=IFCLOCALPLACEMENT(#336,#301);\n#338=IFCLOCALPLACEMENT(#337,#301);\n#339=IFCLOCALPLACEMENT(#338,#301);\n#340=IFCLOCALPLACEMENT(#339,#301);\n#341=IFCLOCALPLACEMENT(#340,#301);\n#342=IFCLOCALPLACEMENT(#341,#301);\n#343=IFCLOCALPLACEMENT(#342,#301);\n#344=IFCLOCALPLACEMENT(#343,#301);\n#345=IFCLOCALPLACEMENT(#344,#301);\n#346=IFCLOCALPLACEMENT(#345,#301);\n#31=IFCCARTESIANPOINT((20.,-9.,-3.625));\n#32=IFCAXIS2PLACEMENT3D(#31,$,$);\n#33=IFCLOCALPLACEMENT(#346,#32);\n#34=IFCCOLUMN('0000000000000000000011',$,'Rotated column',$,$,#33,#30,$,.COLUMN.);\n#40=IFCDIRECTION((0.,0.,2.));\n#41=IFCCARTESIANPOINT((-0.2,0.1));\n#42=IFCAXIS2PLACEMENT2D(#41,$);\n#43=IFCRECTANGLEPROFILEDEF(.AREA.,$,#42,0.6,0.25);\n#44=IFCCARTESIANPOINT((0.5,-0.25,0.));\n#45=IFCAXIS2PLACEMENT3D(#44,$,$);\n#46=IFCEXTRUDEDAREASOLID(#43,#45,#40,2.4);\n#47=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#46));\n#48=IFCPRODUCTDEFINITIONSHAPE($,$,(#47));\n#49=IFCCARTESIANPOINT((-4.,2.,0.));\n#50=IFCAXIS2PLACEMENT3D(#49,$,$);\n#51=IFCLOCALPLACEMENT(#10,#50);\n#52=IFCCOLUMN('0000000000000000000012',$,'Translated column',$,$,#51,#48,$,.COLUMN.);\n#60=IFCDIRECTION((0.,1.,1.));\n#61=IFCEXTRUDEDAREASOLID(#43,#2,#60,2.);\n#62=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#61));\n#63=IFCPRODUCTDEFINITIONSHAPE($,$,(#62));\n#64=IFCCOLUMN('0000000000000000000013',$,'Tilted unsupported',$,$,#10,#63,$,.COLUMN.);\n#80=IFCDIRECTION((0.,0.,-1.));\n#81=IFCCARTESIANPOINT((0.1,-0.2));\n#82=IFCAXIS2PLACEMENT2D(#81,$);\n#83=IFCRECTANGLEPROFILEDEF(.AREA.,$,#82,0.35,0.9);\n#84=IFCCARTESIANPOINT((0.25,0.5,0.2));\n#85=IFCAXIS2PLACEMENT3D(#84,#20,#21);\n#86=IFCEXTRUDEDAREASOLID(#83,#85,#80,1.5);\n#87=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#86));\n#88=IFCPRODUCTDEFINITIONSHAPE($,$,(#87));\n#89=IFCCARTESIANPOINT((5.,-3.,4.));\n#90=IFCAXIS2PLACEMENT3D(#89,$,$);\n#91=IFCLOCALPLACEMENT(#10,#90);\n#92=IFCCOLUMN('0000000000000000000014',$,'Downward column',$,$,#91,#88,$,.COLUMN.);\n#100=IFCCOLUMNTYPE('0000000000000000000020',$,'Ordinary rectangular type',$,$,$,$,$,$,.COLUMN.);\n#101=IFCRELDEFINESBYTYPE('0000000000000000000021',$,$,$,(#34),#100);\n#110=IFCDIRECTION((-1.,0.,0.));\n#111=IFCCARTESIANPOINT((3.,2.,0.5));\n#112=IFCCARTESIANTRANSFORMATIONOPERATOR3D(#21,#110,#111,1.,#20);\n#113=IFCREPRESENTATIONMAP(#2,#29);\n#114=IFCMAPPEDITEM(#113,#112);\n#115=IFCSHAPEREPRESENTATION(#4,'Body','MappedRepresentation',(#114));\n#116=IFCPRODUCTDEFINITIONSHAPE($,$,(#115));\n#117=IFCCARTESIANPOINT((2.,-5.,1.));\n#118=IFCAXIS2PLACEMENT3D(#117,#20,#21);\n#119=IFCLOCALPLACEMENT(#10,#118);\n#120=IFCCOLUMN('0000000000000000000015',$,'Identity mapped column',$,$,#119,#116,$,.COLUMN.);\n#121=IFCCARTESIANPOINT((0.5,0.,0.));\n#122=IFCAXIS2PLACEMENT3D(#121,$,$);\n#128=IFCEXTRUDEDAREASOLID(#25,#27,#20,3.2);\n#129=IFCSHAPEREPRESENTATION(#4,'Body','SweptSolid',(#128));\n#123=IFCREPRESENTATIONMAP(#122,#129);\n#124=IFCMAPPEDITEM(#123,#112);\n#125=IFCSHAPEREPRESENTATION(#4,'Body','MappedRepresentation',(#124));\n#126=IFCPRODUCTDEFINITIONSHAPE($,$,(#125));\n#127=IFCCOLUMN('0000000000000000000016',$,'Ambiguous mapped column',$,$,#119,#126,$,.COLUMN.);\n#70=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000006',$,$,$,(#34,#52,#64,#92,#120,#127),#11);\nENDSEC;\nEND-ISO-10303-21;\n";
export const ifcColumnPlacementExpectedV1 = {
  "version": 1,
  "units": "metres",
  "accepted": [
    {
      "guid": "0000000000000000000011",
      "name": "Rotated column",
      "position": [
        8.7,
        21.6
      ],
      "baseOffset": 1.5,
      "rotation": -1.5707963267948966,
      "height": 3.2,
      "width": 0.4,
      "depth": 0.8,
      "product": {
        "translation": [
          10,
          20,
          1
        ],
        "yaw": 1.5707963267948966
      },
      "solid": {
        "translation": [
          2,
          1,
          0.5
        ],
        "yaw": 1.5707963267948966
      },
      "profile": {
        "translation": [
          0.3,
          0.4,
          0
        ],
        "yaw": 1.5707963267948966
      },
      "ifcTypeGuid": "0000000000000000000020",
      "ifcTypeName": "Ordinary rectangular type",
      "worldPlacementDepth": 40
    },
    {
      "guid": "0000000000000000000012",
      "name": "Translated column",
      "position": [
        -3.7,
        1.85
      ],
      "baseOffset": 0,
      "rotation": 0,
      "height": 2.4,
      "width": 0.6,
      "depth": 0.25,
      "product": {
        "translation": [
          -4,
          2,
          0
        ],
        "yaw": 0
      },
      "solid": {
        "translation": [
          0.5,
          -0.25,
          0
        ],
        "yaw": 0
      },
      "profile": {
        "translation": [
          -0.2,
          0.1,
          0
        ],
        "yaw": 0
      }
    },
    {
      "guid": "0000000000000000000014",
      "name": "Downward column",
      "position": [
        5.45,
        -2.4
      ],
      "baseOffset": 2.7,
      "rotation": 1.5707963267948966,
      "height": 1.5,
      "width": 0.35,
      "depth": 0.9,
      "product": {
        "translation": [
          5,
          -3,
          4
        ],
        "yaw": 0
      },
      "solid": {
        "translation": [
          0.25,
          0.5,
          0.2
        ],
        "yaw": 1.5707963267948966
      },
      "profile": {
        "translation": [
          0.1,
          -0.2,
          0
        ],
        "yaw": 0
      }
    },
    {
      "guid": "0000000000000000000015",
      "name": "Identity mapped column",
      "position": [
        -1.6,
        -3.3
      ],
      "baseOffset": 2,
      "rotation": 0,
      "height": 3.2,
      "width": 0.4,
      "depth": 0.8,
      "product": {
        "translation": [
          2,
          -5,
          1
        ],
        "yaw": 1.5707963267948966
      },
      "mapping": {
        "translation": [
          3,
          2,
          0.5
        ],
        "yaw": 1.5707963267948966
      },
      "solid": {
        "translation": [
          2,
          1,
          0.5
        ],
        "yaw": 1.5707963267948966
      },
      "profile": {
        "translation": [
          0.3,
          0.4,
          0
        ],
        "yaw": 1.5707963267948966
      }
    }
  ],
  "skipped": [
    {
      "guid": "0000000000000000000013",
      "reason": "tilted-extrusion"
    },
    {
      "guid": "0000000000000000000016",
      "reason": "nonidentity-mapping-origin",
      "origin": [
        0.5,
        0,
        0
      ]
    }
  ]
} as const;
