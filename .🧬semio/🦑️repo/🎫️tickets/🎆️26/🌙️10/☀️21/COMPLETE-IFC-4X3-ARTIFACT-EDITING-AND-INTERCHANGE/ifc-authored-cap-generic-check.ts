/** 🧰 Uses the existing bounded standalone virtual typecheck. */
import {resolve,dirname} from 'node:path';
import {appPath} from './ifc-keyboard-snapshot-overlay.ts';
import {capWorldUpdates} from './ifc-authored-cap-generic-overlay.ts';
import {standaloneReleaseCommand} from './ifc-standalone-release-command.ts';
const root=dirname(appPath);await standaloneReleaseCommand({app:appPath,html:resolve(root,'index.html'),build:resolve(root,'build.ts'),scope:'ifc-authored-cap-r364',updates:capWorldUpdates(),plan:[],planFile:'ifc-standalone-r999-plan.json'});
