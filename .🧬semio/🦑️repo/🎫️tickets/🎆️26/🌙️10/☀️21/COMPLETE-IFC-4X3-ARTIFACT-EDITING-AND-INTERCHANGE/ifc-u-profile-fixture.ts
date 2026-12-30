import {text as ellipse,reflected as ellipseReflected} from './ifc-ellipse-profile-fixture.ts';
const change=(s:string)=>s.replace("IFCELLIPSEPROFILEDEF(.AREA.,'Ellipse',#11,2.,1.)","IFCUSHAPEPROFILEDEF(.AREA.,'Channel',#11,4.,2.,0.5,0.5,$,$,$)");
export const text=change(ellipse),reflected=change(ellipseReflected);
