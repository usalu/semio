/** 🏷️ The variable a reader sets to say how much its wave of projects is waited for: `waited` when others wait for the result although the read itself gives way on its own machine (the graph server reads the graph for the whole fleet). */
export const OWNER_WAVE_ENVIRONMENT_V1="SEMIO_GRAPH_OWNER_WAVE";

/** 🥇️ The priority a wave is published with, the lowest is served first: 0 for a read somebody waits for (a command, a selection that admits its owners, a read that says so), 1 for any other background read. Giving way on the own machine (`SEMIO_GRAPH_BACKGROUND`) and being served late by the fleet are two different things.
 * @see ../../🟦️.ts `ownerPoolWaveOrderV1` */
export const ownerWavePriorityV1=(environment:Readonly<Record<string,string|undefined>>,admitted:boolean):0|1=>admitted||environment.SEMIO_GRAPH_BACKGROUND!=="1"||environment[OWNER_WAVE_ENVIRONMENT_V1]==="waited"?0:1;
