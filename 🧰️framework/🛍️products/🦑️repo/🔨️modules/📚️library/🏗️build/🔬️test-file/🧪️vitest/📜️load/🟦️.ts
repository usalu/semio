import {loadConfigFromFile} from "vite";
import {configDefaults} from "vitest/config";
import {TEST_FILE_VITEST_SELECTION_PREFIX} from "../selection-result.ts";

/** 📜️ Loads one Vitest config as the isolated child of the selection reader and prints the fields that select files as one tagged JSON line; the config runs outside the captured source image, so the packages it imports resolve as in any editor or CI run.
 * @see ../🟦️.ts */
const [path,directory]=process.argv.slice(2);
const loaded=await loadConfigFromFile({command:"serve",mode:"test",isSsrBuild:false,isPreview:false},path!,directory,"silent",undefined,"runner");
const config=loaded?.config as {root?:string;test?:{root?:string;dir?:string;include?:readonly string[];includeSource?:readonly string[];exclude?:readonly string[];environment?:string;browser?:{enabled?:boolean}}}|undefined;
process.stdout.write("\n"+TEST_FILE_VITEST_SELECTION_PREFIX+JSON.stringify(config===undefined?null:{root:config.root,test:{root:config.test?.root,dir:config.test?.dir,include:config.test?.include??configDefaults.include,includeSource:config.test?.includeSource,exclude:config.test?.exclude??configDefaults.exclude,environment:config.test?.environment,browser:{enabled:config.test?.browser?.enabled}}})+"\n");
