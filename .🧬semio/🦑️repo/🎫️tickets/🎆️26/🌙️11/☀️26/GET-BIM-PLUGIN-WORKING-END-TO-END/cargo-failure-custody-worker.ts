import {CargoFailureCustodyV1} from "./cargo-failure-custody.ts";
import {dirname,join} from "node:path";
const custody=new CargoFailureCustodyV1(process.argv[2]);custody.observe({reason:"compiler-message",message:{level:"error",message:process.argv[2]}});custody.finish(process.env,1,null,id=>join(dirname(process.env.SEMIO_RUN_DIRECTORY!),id));
