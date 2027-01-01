/** 📦 Builds only a ticket-local positive texture editor candidate. */
import {dirname,resolve} from "node:path";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {currentPositiveEditorBase} from "./ifc-positive-editor-base.ts";
import {positiveEditorUpdates} from "./ifc-positive-editor-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
export const updates=positiveEditorUpdates(currentPositiveEditorBase());
if(import.meta.main)await standaloneReleaseCommand({app:appPath,html:resolve(dirname(appPath),"index.html"),build:resolve(dirname(appPath),"build.ts"),updates,scope:"ifc-positive-editor-experiment",plan:[],planFile:"ifc-standalone-r999-plan.json"});
