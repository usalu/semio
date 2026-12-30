import {text as base} from "./ifc-csg-type-fixture.ts";
export function booleanFixture(mode:"direct"|"wrapped"|"empty"|"clipping"|"reflected"="direct"):string{
 const leaf=mode==="wrapped"?"#1021":"#4012",body=mode==="reflected"?"#4020":leaf;
 let s=base.replace("#1020= IFCSHAPEREPRESENTATION(#202,'Body','CSG',(#1021));","#1020= IFCSHAPEREPRESENTATION(#202,'Body','CSG',("+body+"));");
 if(mode==="wrapped")s=s.replace("#1021= IFCCSGSOLID(#1022);","#1021= IFCCSGSOLID(#4012);");
 const second=mode==="empty"?"#1022":"#4011",kind=mode==="clipping"?"IFCBOOLEANCLIPPINGRESULT":"IFCBOOLEANRESULT";
 const extra="#4008=IFCCARTESIANPOINT((-500.,-600.,-100.));\n#4009=IFCAXIS2PLACEMENT3D(#4008,$,$);\n#4011=IFCBLOCK(#4009,500.,1200.,2200.);\n#4012="+kind+"(.DIFFERENCE.,#1022,"+second+");\n#4013=IFCSHAPEREPRESENTATION(#202,'Body','CSG',(#4012));\n#4014=IFCREPRESENTATIONMAP(#4001,#4013);\n#4015=IFCDIRECTION((-1.,0.,0.));\n#4016=IFCDIRECTION((0.,1.,0.));\n#4017=IFCDIRECTION((0.,0.,1.));\n#4018=IFCCARTESIANTRANSFORMATIONOPERATOR3D(#4015,#4016,#4000,1.,#4017);\n#4020=IFCMAPPEDITEM(#4014,#4018);\n";
 return s.replace(/ENDSEC;\s*END-ISO-10303-21;/,extra+"ENDSEC;\nEND-ISO-10303-21;");
}

export const repeatedText=booleanFixture("direct").replace("#1020= IFCSHAPEREPRESENTATION(#202,'Body','CSG',(#4012));","#1020= IFCSHAPEREPRESENTATION(#202,'Body','CSG',(#4012,#4012));");
