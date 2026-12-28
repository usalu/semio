import {runProcessTestSuiteV1 as runUnguardedSuiteV1,type ProcessTestSuiteRunV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🏃️run/🟦️.ts";
import {testFileBannedV1,testFilePlaceV1,TEST_FILE_BANNED_EXIT_V1} from "../🟦️.ts";

/** 🗂️ The suite runner of the library: every suite of `repo test` and `repo run` starts through it, so a file the ban list names is left out, named with the suite that contains it, and the suite does not pass. A suite run counts as a plain call (or a worker's), never as a run in an overlay.
 * @see ../🔣️.json */
export const runProcessTestSuiteV1=(run:ProcessTestSuiteRunV1):Promise<void>=>runUnguardedSuiteV1({...run,admit:(files,suite)=>({exitCode:TEST_FILE_BANNED_EXIT_V1,...testFileBannedV1({root:run.checkout,liveRoot:run.environment.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??run.checkout,files,place:testFilePlaceV1(run.environment,false),environment:run.environment,language:run.environment.SEMIO_LANGUAGE==="de"?"de":"en",selection:"suite "+suite})})});
