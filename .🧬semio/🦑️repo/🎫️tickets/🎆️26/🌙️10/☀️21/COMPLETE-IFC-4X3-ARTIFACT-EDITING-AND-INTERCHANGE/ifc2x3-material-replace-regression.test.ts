import {withStalePropertyRegression} from "./ifc2x3-material-stale-regression.ts";
import {plugin} from 'bun';
import {resolve,dirname} from 'node:path';
import {guardedTestUpdates} from './ifc2x3-material-replace-portable.ts';
const file=resolve(import.meta.dirname,'ifc2x3-direct-material-browser.test.ts'),contents=withStalePropertyRegression(guardedTestUpdates().get(file)!);plugin({name:'material-regression',setup(build){build.onLoad({filter:/ifc2x3-direct-material-browser[.]test[.]ts$/},args=>args.path===file?{contents,loader:'ts',resolveDir:dirname(file)}:undefined)}});await import('./ifc2x3-direct-material-browser.test.ts');
