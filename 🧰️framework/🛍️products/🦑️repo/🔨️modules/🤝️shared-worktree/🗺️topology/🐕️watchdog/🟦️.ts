import {compileJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import policy from "./🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🐕️ The limits of the liveness watchdog, declared once in `./🔣️.json` (schema `./🧬️schema/🔣️.json`). */
export type WatchdogLimitsV1=Readonly<typeof policy.limits>;

/** 🐕️ What the watchdog remembers between two ticks: the failed ticks in a row and when the first one happened, the stage of the episode, when that stage began and when it rebooted the machine (epoch seconds, pruned to the reboot window). */
export type WatchdogStateV1=Readonly<{failures:number;since:number;stage:"ok"|"evidence"|"detach"|"held";stageAt:number;reboots:readonly number[]}>;

/** 🐕️ The decision of a tick: nothing, capture `evidence`, capture the `detach` stage evidence, `reboot`, or `rate-limited` (the reboot budget is spent: evidence again, the machine stays up). */
export type WatchdogActionV1="none"|"evidence"|"detach"|"reboot"|"rate-limited";

/** 🐕️ The platforms that have a watchdog service. */
export type WatchdogPlatformV1="macos"|"linux"|"windows";

/** 📜️ The declared policy: limits, probes, install paths, labels and log texts. */
export const WATCHDOG_POLICY_V1=Object.freeze(policy);

/** 🐕️ The state before the first tick. */
export const WATCHDOG_STATE_ZERO_V1:WatchdogStateV1=Object.freeze({failures:0,since:0,stage:"ok",stageAt:0,reboots:Object.freeze([] as number[])});

/** 🛡️ Validates a value against one definition of the watchdog schema and throws the first violation. */
export function requireWatchdogShapeV1(definition:"Policy"|"Fixture",value:unknown):void{
 const errors=compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},schema).validate(value);
 if(errors.length)throw Error(`${definition}: ${errors[0]}`);
}

/** ⚖️ Decides what one tick does. A tick within `bootGraceSeconds` of the boot or without a failed probe ends the episode. A failed tick counts; once `failureThreshold` of them in a row span `windowSeconds` the decision is `evidence`, the next failed tick `detach`, and `graceSeconds` after that, while still failing, `reboot` (recorded) unless `maxReboots` happened within `rebootWindowSeconds`: then `rate-limited` once, and a later reboot as soon as the window has a free slot. The sh and PowerShell programs implement the same decision and answer the steps of `./🧪️tests/🔣️.json` alike. */
export function decideWatchdogV1(limits:WatchdogLimitsV1,state:WatchdogStateV1,input:Readonly<{at:number;uptime:number;failed:boolean}>):Readonly<{action:WatchdogActionV1;state:WatchdogStateV1}>{
 const kept=state.reboots.filter(time=>input.at-time<limits.rebootWindowSeconds);
 if(input.uptime<limits.bootGraceSeconds||!input.failed)return {action:"none",state:{...WATCHDOG_STATE_ZERO_V1,reboots:kept}};
 const failures=state.failures+1,since=state.failures===0?input.at:state.since,base:WatchdogStateV1={failures,since,stage:state.stage,stageAt:state.stageAt,reboots:kept};
 const moved=(stage:WatchdogStateV1["stage"],action:WatchdogActionV1,reboots=kept):ReturnType<typeof decideWatchdogV1>=>({action,state:{...base,stage,stageAt:input.at,reboots}});
 if(state.stage==="ok")return failures>=limits.failureThreshold&&input.at-since>=limits.windowSeconds?moved("evidence","evidence"):{action:"none",state:base};
 if(state.stage==="evidence")return moved("detach","detach");
 if(state.stage==="detach"){
  if(input.at-state.stageAt<limits.graceSeconds)return {action:"none",state:base};
  return kept.length<limits.maxReboots?moved("detach","reboot",[...kept,input.at]):moved("held","rate-limited");
 }
 return kept.length<limits.maxReboots?moved("detach","reboot",[...kept,input.at]):{action:"none",state:base};
}

/** 🔔️ The log line of an action in English and German in one line (`none` has none). */
export function watchdogTextV1(action:Exclude<WatchdogActionV1,"none">,values:Readonly<{seconds?:number;directory?:string;count?:number;hours?:number}>={}):string{
 const key=action==="rate-limited"?"RateLimited":`${action[0]!.toUpperCase()}${action.slice(1)}`,texts=policy.texts as Readonly<Record<string,string>>;
 const fill=(language:"en"|"de"):string=>texts[`${language}${key}`]!.replace("{seconds}",String(values.seconds??0)).replace("{directory}",values.directory??"").replace("{count}",String(values.count??0)).replace("{hours}",String(values.hours??0));
 return `${fill("en")} / ${fill("de")}`;
}

const xml=(text:string):string=>text.replaceAll("&","&amp;").replaceAll("<","&lt;"),placeholderHome="__WORKER_HOME__",placeholderPort="__SSH_PORT__";
const directoriesOf=(platform:WatchdogPlatformV1):Readonly<{program:string;state:string;evidence:string}>=>{
 const paths=policy.paths;
 return platform==="macos"?{program:paths.macosProgram,state:paths.macosState,evidence:paths.macosEvidence}:platform==="linux"?{program:paths.linuxProgram,state:paths.linuxState,evidence:paths.linuxEvidence}:{program:paths.windowsProgram,state:paths.windowsState,evidence:paths.windowsEvidence};
};

/** 🧰️ The named pieces of the watchdog service of one platform, for the provisioning scripts (`repo topology worker-service --part watchdog-...`): `watchdog-target` and `watchdog-definition` (the LaunchDaemon plist, the systemd service unit or the Scheduled Task XML of the SYSTEM account), on Linux `watchdog-timer-target` and `watchdog-timer-definition`, `watchdog-program-directory`, `watchdog-state-directory`, `watchdog-evidence-directory` and `watchdog-config` (the `key=value` lines the program reads: the worker home, the worktree root, the state directory of the worker, the sshd port; `__WORKER_HOME__` and `__SSH_PORT__` are replaced by the provisioning). Everything runs as root or SYSTEM from outside the worktree, so no replicated file can stop it. */
export function watchdogPartsV1(platform:WatchdogPlatformV1,worktree:string,entry:string):Readonly<Record<string,string>>{
 const {program,state,evidence}=directoriesOf(platform),interval=policy.limits.intervalSeconds,labels=policy.labels,windows=platform==="windows";
 const common={"watchdog-program-directory":program,"watchdog-state-directory":state,"watchdog-evidence-directory":evidence,"watchdog-config":[`home=${placeholderHome}`,`worktree=${worktree}`,`state=${entry}`,`sshPort=${placeholderPort}`].join(windows?"\r\n":"\n")};
 if(platform==="macos")return Object.freeze({...common,"watchdog-target":`/Library/LaunchDaemons/${labels.macosLabel}.plist`,"watchdog-definition":['<?xml version="1.0" encoding="UTF-8"?>','<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">','<plist version="1.0">','<dict>',
  `<key>Label</key><string>${labels.macosLabel}</string>`,`<key>ProgramArguments</key><array><string>/bin/sh</string><string>${xml(program)}/watchdog.sh</string><string>tick</string></array>`,
  `<key>StartInterval</key><integer>${interval}</integer>`,"<key>RunAtLoad</key><true/>","<key>ProcessType</key><string>Interactive</string>","<key>EnvironmentVariables</key><dict><key>PATH</key><string>/usr/bin:/bin:/usr/sbin:/sbin</string></dict>",
  `<key>StandardOutPath</key><string>${xml(evidence)}/launchd.log</string>`,`<key>StandardErrorPath</key><string>${xml(evidence)}/launchd.log</string>`,"</dict>","</plist>",""].join("\n")});
 if(platform==="linux")return Object.freeze({...common,"watchdog-target":`/etc/systemd/system/${labels.linuxService}.service`,"watchdog-definition":["[Unit]","Description=semio fleet liveness watchdog (probes, evidence, detach, reboot)","","[Service]","Type=oneshot",`ExecStart=/bin/sh "${program}/watchdog.sh" tick`,"TimeoutStartSec=120","Nice=-5",""].join("\n"),
  "watchdog-timer-target":`/etc/systemd/system/${labels.linuxService}.timer`,"watchdog-timer-definition":["[Unit]","Description=semio fleet liveness watchdog tick","","[Timer]","OnBootSec=30",`OnUnitActiveSec=${interval}`,"AccuracySec=1","","[Install]","WantedBy=timers.target",""].join("\n")});
 return Object.freeze({...common,"watchdog-target":labels.windowsTask,"watchdog-definition":['<?xml version="1.0" encoding="UTF-16"?>','<Task version="1.3" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">',
  "<RegistrationInfo><Description>semio fleet liveness watchdog (probes, evidence, detach, reboot)</Description></RegistrationInfo>",
  '<Triggers><TimeTrigger><Enabled>true</Enabled><StartBoundary>2026-01-01T00:00:00</StartBoundary><Repetition><Interval>PT1M</Interval><StopAtDurationEnd>false</StopAtDurationEnd></Repetition></TimeTrigger></Triggers>',
  '<Principals><Principal id="Author"><UserId>S-1-5-18</UserId><RunLevel>HighestAvailable</RunLevel></Principal></Principals>',
  "<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><StartWhenAvailable>true</StartWhenAvailable><RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable><AllowStartOnDemand>true</AllowStartOnDemand><WakeToRun>false</WakeToRun><RestartOnFailure><Interval>PT1M</Interval><Count>255</Count></RestartOnFailure><ExecutionTimeLimit>PT0S</ExecutionTimeLimit></Settings>",
  '<Actions Context="Author"><Exec><Command>powershell.exe</Command>',`<Arguments>${xml(`-NoProfile -ExecutionPolicy Bypass -File "${program}\\watchdog.ps1" run`)}</Arguments></Exec></Actions>`,"</Task>"].join("\n")});
}
