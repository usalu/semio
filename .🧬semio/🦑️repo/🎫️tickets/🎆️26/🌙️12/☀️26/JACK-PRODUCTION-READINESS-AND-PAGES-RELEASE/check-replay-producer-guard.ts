import {PRODUCER, EXPECTED_COMMAND, validTerminal, validRunning, successfulTerminal, validRunningIdentity, PRODUCER_START, RUN_START} from './replay-producer-guard.ts';
const base={version:1,id:PRODUCER,pid:37121,command:EXPECTED_COMMAND,state:'finished',exitCode:0,startedAtMs:RUN_START,finishedAtMs:RUN_START+1};
const cases:[[unknown,boolean],...Array<[unknown,boolean]>]=[[base,true],[{...base,state:'failed',exitCode:1},true],[{...base,state:'running',exitCode:undefined,finishedAtMs:undefined},false],[{...base,exitCode:undefined},false],[{...base,pid:3},false],[{...base,command:'other'},false],[{...base,finishedAtMs:RUN_START-1},false],[{...base,state:'unknown'},false],[{...base,state:'finished',exitCode:1},false],[{...base,state:'failed',exitCode:0},false],[{...base,startedAtMs:-1},false],[null,false]];
for(const [row,expected] of cases)if(validTerminal(row)!==expected)throw Error('producer guard case failed');
console.log('producer guard: '+cases.length+' cases passed');

const running={...base,state:'running',exitCode:undefined,finishedAtMs:undefined};
const runningCases:[[unknown,boolean],...Array<[unknown,boolean]>]=[[running,true],[{...running,pid:3},false],[{...running,exitCode:0},false],[{...running,finishedAtMs:11},false],[{...running,command:'other'},false],[null,false]];
for(const [row,expected] of runningCases)if(validRunning(row)!==expected)throw Error('producer running case failed');
if(!successfulTerminal(base)||successfulTerminal({...base,state:'failed',exitCode:1})||successfulTerminal(running))throw Error('successful terminal case failed');
console.log('producer wait guard: '+runningCases.length+' running and 3 terminal cases passed');

const identityCases:[[number|'gone'|'unknown',boolean],...Array<[number|'gone'|'unknown',boolean]>]=[[PRODUCER_START,true],[PRODUCER_START+6000,false],['gone',false],['unknown',false]];
for(const [observed,expected] of identityCases)if(validRunningIdentity(running,observed)!==expected)throw Error('producer identity case failed');
console.log('producer identity: '+identityCases.length+' cases passed');
