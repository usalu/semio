import definition from "./🧬️schema/🔣️.json" with {type:"json"};
import scenarioSet from "./🎯️scenarios/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../..//🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 🔓️ The metrics a first-open probe yields. */
export type OpenMetricV1="fuelPerSecond"|"fuelSpent"|"wallMs";
/** 📐️ The numbers one first open measured, by metric. */
export type OpenValuesV1=Readonly<Partial<Record<OpenMetricV1,number>>>;
/** 🎬️ One declared scenario: the shipped plugin component to build, the app and actor it opens and the bounds of the open. */
export type OpenScenarioV1=Readonly<{id:string;title:Readonly<{en:string;de:string}>;plugin:string;manifest:string;dist:string;app:string;fuelCap:number;quantum:number;minimumFuel:number}>;
/** 📒️ The declared scenarios of the first-open probes. */
export type OpenScenarioSetV1=Readonly<{version:1;scenarios:readonly OpenScenarioV1[]}>;
/** 📤️ The line the Rust probe prints: the guest fuel the turns spent, their wall time, how many turns ran and whether the open settled within the fuel cap. */
export type OpenLineV1=Readonly<{fuel:number;wallMs:number;turns:number;settled:boolean;fuelPerSecond:number}>;
/** 📦️ What a scenario run yields: the scenario and its closed values. */
export type OpenOutcomeV1=Readonly<{version:1;scenario:string;values:OpenValuesV1}>;

/** 🧭️ The schema of the scenarios, of the line the probe prints and of the outcome; the same document drives the runner, the validators of every language and the oracle. */
export const openSchemaV1=definition;
/** 🧱️ The fixed parts of the probe: the marker lines, the cargo command, the environment variables and the bounds. */
export const openPolicyV1=definition.definitions.Policy.const;
/** 🗺️ The declared scenarios. */
export const openScenariosV1:OpenScenarioSetV1=scenarioSet as unknown as OpenScenarioSetV1;

const both=(english:string,german:string)=>`${english}\n${german}`;

/** 🔎️ Admits the declared scenarios against their schema and lists every inconsistency: a duplicate id, a quantum beyond the cap, a cap beyond the policy or a minimum the cap cannot reach. */
export function openScenarioIssuesV1(value:unknown=scenarioSet):string[]{
 const issues=validateJsonSchemaSubset(definition.definitions.Scenarios,value,definition).map(String);
 if(issues.length)return issues;
 const seen=new Set<string>(),found:string[]=[];
 for(const row of (value as OpenScenarioSetV1).scenarios){
  if(seen.has(row.id))found.push(`duplicate scenario ${row.id}`);seen.add(row.id);
  if(row.quantum>row.fuelCap)found.push(`${row.id}: quantum exceeds the fuel cap`);
  if(row.fuelCap>openPolicyV1.maximumFuelCap)found.push(`${row.id}: fuel cap exceeds ${openPolicyV1.maximumFuelCap}`);
  if(row.minimumFuel>row.fuelCap)found.push(`${row.id}: minimum fuel exceeds the fuel cap`);
 }
 return found;
}

/** 🌱️ The environment variables that tell the Rust probe which shipped component to build, which app to open and how much fuel to spend. */
export function openEnvironmentV1(scenario:OpenScenarioV1):Record<string,string>{
 const names=openPolicyV1.variables;
 return {[names.manifest]:scenario.manifest,[names.dist]:scenario.dist,[names.app]:scenario.app,[names.fuelCap]:String(scenario.fuelCap),[names.quantum]:String(scenario.quantum)};
}

/** 🧮️ Turns the line of a probe into the metrics: the rate is the fuel divided by the wall seconds, never taken from the line, so a probe cannot misreport it. An open that spent less than the scenario's minimum fuel is refused, since a rate over a few turns says nothing about the interpreter. */
export function openValuesV1(scenario:OpenScenarioV1,line:OpenLineV1):OpenValuesV1{
 if(validateJsonSchemaSubset(definition.definitions.Line,line,definition).length||!(line.wallMs>0))throw Error(both(`The first-open line of ${scenario.id} is not a closed line with a positive wall time`,`Die Zeile der ersten Öffnung von ${scenario.id} ist keine geschlossene Zeile mit positiver Wanddauer`));
 if(line.fuel<scenario.minimumFuel)throw Error(both(`The first open of ${scenario.id} spent ${line.fuel} fuel, fewer than the ${scenario.minimumFuel} that make a rate meaningful`,`Die erste Öffnung von ${scenario.id} verbrauchte ${line.fuel} Treibstoff, weniger als die ${scenario.minimumFuel}, die eine Rate aussagekräftig machen`));
 return Object.freeze({fuelPerSecond:line.fuel/(line.wallMs/1000),fuelSpent:line.fuel,wallMs:line.wallMs});
}

/** 🔬️ Reads the last marker line of the output of the Rust probe and returns its closed line; no marker line is a failed probe. */
export function openLineFromOutputV1(scenario:string,output:string):OpenLineV1{
 const marker=openPolicyV1.marker+" ",row=output.split(/\r?\n/u).filter(text=>text.startsWith(marker)).at(-1);
 if(row===undefined)throw Error(both(`The first-open probe of ${scenario} printed no ${openPolicyV1.marker} line`,`Die Sonde der ersten Öffnung von ${scenario} gab keine ${openPolicyV1.marker}-Zeile aus`));
 try{return JSON.parse(row.slice(marker.length)) as OpenLineV1;}catch{throw Error(both(`The ${openPolicyV1.marker} line of ${scenario} is not JSON`,`Die ${openPolicyV1.marker}-Zeile von ${scenario} ist kein JSON`));}
}

/** 📦️ Closes the values of one scenario as the closed outcome schema wants them. */
export function openOutcomeV1(scenario:string,values:OpenValuesV1,set:OpenScenarioSetV1=openScenariosV1):OpenOutcomeV1{
 if(!set.scenarios.some(row=>row.id===scenario))throw Error(both(`Unknown first-open scenario: ${scenario}`,`Unbekanntes Szenario der ersten Öffnung: ${scenario}`));
 const outcome={version:1 as const,scenario,values};
 if(validateJsonSchemaSubset(definition.definitions.Outcome,outcome,definition).length)throw Error(both(`The outcome of ${scenario} is not a closed outcome`,`Das Ergebnis von ${scenario} ist kein geschlossenes Ergebnis`));
 return Object.freeze(outcome);
}
