import {text as ellipse,reflected as ellipseReflected} from "./ifc-ellipse-profile-fixture.ts";
const old="IFCELLIPSEPROFILEDEF(.AREA.,'Ellipse',#11,2.,1.)",next="IFCRECTANGLEHOLLOWPROFILEDEF(.AREA.,'Hollow rectangle',#11,4.,2.,0.2,$,$)";
if(!ellipse.includes(old)||!ellipseReflected.includes(old))throw Error("hollow rectangle fixture source");
export const text=ellipse.replace(old,next),reflected=ellipseReflected.replace(old,next);
