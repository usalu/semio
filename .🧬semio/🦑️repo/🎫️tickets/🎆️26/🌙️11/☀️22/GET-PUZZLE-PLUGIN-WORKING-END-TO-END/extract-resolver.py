from pathlib import Path
b=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build')
g=b/'🚉️land/🔬️gates/🟦️.ts';r=b/'🚉️land/🔁️recheck/🟦️.ts';s=g.read_text();t=r.read_text()
a=s.index('/** 🧭️ The existing file a relative module');z=s.index('const resolves=',a);relative=s[a:z];s=s[:a]+s[z:]
s=s.replace('const EXTENSIONS=[".ts",".tsx",".mts",".cts",".mjs",".cjs",".js"],SKIPPED=', 'const SKIPPED=').replace('EXTENSIONS.some(', 'LAND_SCRIPT_EXTENSIONS_V1.some(').replace('dirname,join,normalize,resolve','dirname,join,resolve')
s='import {LAND_SCRIPT_EXTENSIONS_V1,landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";\n'+s
a=t.index('type TsPathsV1=');z=t.index('/** 🕸️ The files a set of sources',a);bare=t[a:z];t=t[:a]+t[z:];t=t.replace('import {resolveModuleV1} from "../../../../../../../🔨️modules/⚙️runtime/🪶️portable/🧭️resolve/🟦️.ts";\n','').replace('basename,dirname,isAbsolute,relative,resolve,sep','dirname,isAbsolute,relative,resolve,sep').replace('landDeclaredTestsV1,landResolveSpecifierV1,landSpecifiersV1','landDeclaredTestsV1,landSpecifiersV1');t='import {landBareResolverV1,landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";\n'+t
o=b/'🚉️land/🧭️resolver/🟦️.ts';o.parent.mkdir(exist_ok=True);o.write_text('''import {existsSync,readFileSync,realpathSync,statSync} from "node:fs";
import {basename,dirname,isAbsolute,join,normalize,relative,resolve,sep} from "node:path";
import {resolveModuleV1} from "../../../../../../../🔨️modules/⚙️runtime/🪶️portable/🧭️resolve/🟦️.ts";

/** 📄️ Source extensions considered by the landing resolver. */
export const LAND_SCRIPT_EXTENSIONS_V1=[".ts",".tsx",".mts",".cts",".mjs",".cjs",".js"];

'''+relative.replace('EXTENSIONS','LAND_SCRIPT_EXTENSIONS_V1')+bare)
g.write_text(s);r.write_text(t)
u=b/'📸️snapshot/🧊️frozen/📋️used/🟦️.ts';v=u.read_text().replace('🚉️land/🔁️recheck/🟦️.ts','🚉️land/🧭️resolver/🟦️.ts');u.write_text(v)
u=b/'🚉️land/🧪️tests/🟦️.ts';v=u.read_text().replace('import {landBareResolverV1,landChangedLiveV1','import {landBareResolverV1} from "../🧭️resolver/🟦️.ts";\nimport {landChangedLiveV1');u.write_text(v)
