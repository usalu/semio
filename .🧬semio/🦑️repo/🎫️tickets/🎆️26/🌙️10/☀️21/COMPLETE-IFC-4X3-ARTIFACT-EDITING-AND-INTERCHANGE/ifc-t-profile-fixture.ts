import { text as ellipse,reflected as ellipseReflected } from "./ifc-ellipse-profile-fixture.ts";
export const dimensions="4.,2.,0.5,0.5,$,$,$,$,$";
const change=(source:string)=>source.replace("IFCELLIPSEPROFILEDEF(.AREA.,'Ellipse',#11,2.,1.)","IFCTSHAPEPROFILEDEF(.AREA.,'T section',#11,"+dimensions+")");
export const text=change(ellipse),reflected=change(ellipseReflected);
