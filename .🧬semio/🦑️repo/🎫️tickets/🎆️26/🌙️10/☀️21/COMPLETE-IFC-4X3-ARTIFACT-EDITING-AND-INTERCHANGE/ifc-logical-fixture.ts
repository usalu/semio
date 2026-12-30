import {resolve} from 'node:path';
const root=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any'),base=await Bun.file(resolve(root,'📚️examples/🎬️demo/🏗️.ifc')).text();
export const text=base.replace(/ENDSEC;\s*END-ISO-10303-21;/,"#17=IFCPROPERTYSINGLEVALUE('Decision',$,IFCLOGICAL(.U.),$);\n#18=IFCPROPERTYSET('0CCCCCCCCCCCCCCCCCCCCC',$,'Status',$,(#17));\n#19=IFCRELDEFINESBYPROPERTIES('0DDDDDDDDDDDDDDDDDDDDD',$,$,$,(#16),#18);\nENDSEC;\nEND-ISO-10303-21;");
