import {makeRevolveFixture} from "./ifc-revolve-fixture.ts";
export async function makeTypeRevolve(unit:"radian"|"degree"|"over"="radian"):Promise<string>{
 let source=await makeRevolveFixture("full-turn");
 if(unit==="degree")source=source.replace("#13=IFCREVOLVEDAREASOLID(#12,#4,#19,6.283185307179586);","#13=IFCREVOLVEDAREASOLID(#12,#4,#19,360.);").replace("#7=IFCUNITASSIGNMENT((#6,#24));","#7=IFCUNITASSIGNMENT((#6,#25));").replace("#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);","#24=IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.);\n#25=IFCCONVERSIONBASEDUNIT(#26,.PLANEANGLEUNIT.,'DEGREE',#27);\n#26=IFCDIMENSIONALEXPONENTS(0,0,0,0,0,0,0);\n#27=IFCMEASUREWITHUNIT(IFCPLANEANGLEMEASURE(0.017453292519943295),#24);");
 if(unit==="over")source=source.replace("6.283185307179586","6.283185307179587");
 const extra="#30=IFCCARTESIANPOINT((1.,2.,3.));\n#31=IFCAXIS2PLACEMENT3D(#30,$,$);\n#32=IFCREPRESENTATIONMAP(#31,#14);\n#33=IFCBOILERTYPE('2n5ASfQfT84eP9h$zLLJ4A',$,'type',$,$,$,(#32),$,$,.NOTDEFINED.);\n";
 const end="ENDSEC;\nEND-ISO-10303-21;";if(source.split(end).length!==2)throw Error("fixture end");return source.replace(end,extra+end);
}
