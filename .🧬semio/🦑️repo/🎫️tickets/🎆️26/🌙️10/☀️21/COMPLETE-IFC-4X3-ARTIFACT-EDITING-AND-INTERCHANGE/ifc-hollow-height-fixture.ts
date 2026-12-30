import {roundRadiusFixture} from './ifc-round-radius-fixture.ts';
export async function hollowHeightFixture(){const source=await roundRadiusFixture();const text=source.replace('#17=IFCCIRCLEPROFILEDEF(.AREA.,$,#16,0.2);','#17=IFCCIRCLEHOLLOWPROFILEDEF(.AREA.,$,#16,0.2,0.05);');if(text===source)throw Error('missing hollow profile anchor');return text;}
