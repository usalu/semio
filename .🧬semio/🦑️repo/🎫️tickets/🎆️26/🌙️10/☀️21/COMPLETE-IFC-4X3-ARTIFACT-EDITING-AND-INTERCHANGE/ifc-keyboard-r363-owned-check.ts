/** 🧰 Uses the existing bounded standalone virtual typecheck. */
import {resolve,dirname} from 'node:path';
import {appPath} from './ifc-keyboard-snapshot-overlay.ts';
import {r363OwnedUpdates} from './ifc-keyboard-r363-owned-overlay.ts';
import {standaloneReleaseCommand} from './ifc-standalone-release-command.ts';
const root=dirname(appPath);await standaloneReleaseCommand({app:appPath,html:resolve(root,'index.html'),build:resolve(root,'build.ts'),scope:'ifc-r363-owned-experiment',updates:r363OwnedUpdates(),plan:[],planFile:'ifc-standalone-r999-plan.json'});
