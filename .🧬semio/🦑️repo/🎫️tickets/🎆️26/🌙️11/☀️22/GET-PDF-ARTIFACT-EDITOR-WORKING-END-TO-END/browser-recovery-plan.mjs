import {spawnSync} from 'node:child_process';
import {join} from 'node:path';
import {plan} from './static-acceptance-plan.mjs';
import {groupPlan,digest} from './browser-recovery-core.mjs';
export function watcherPlan(root,release,site,prefix){const result=spawnSync('repo',['tools','exec','--light','node','--',join(root,'wait-static-candidate.cjs'),release,site,prefix,'--plan'],{encoding:'utf8'});if(result.status!==0)throw Error('watcher plan unavailable');const text=result.stdout,first=text.indexOf('{'),last=text.lastIndexOf('}');if(first<0||last<first)throw Error('invalid watcher plan');const value=JSON.parse(text.slice(first,last+1));if(!Array.isArray(value.jobs)||!value.jobs.length||new Set(value.jobs.map(x=>x.name)).size!==value.jobs.length)throw Error('invalid watcher groups');return value}
export function selectedGroup(watcher,name){const group=watcher.jobs.find(x=>x.name===name);if(!group)throw Error('unknown group');const args=group.args.slice(group.args.indexOf('--site'));if(args[0]!=='--site')throw Error('missing group plan');const selection=plan(args),contract=groupPlan(group,selection);return {group,selection,contract,hash:digest(JSON.stringify(contract))}}
