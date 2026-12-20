import {remoteCacheFetchV1,resolveRemoteCacheV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
const workspace="/Users/ueli/Documents/semio",environment={...process.env,SEMIO_WORKSPACE_ROOT:workspace} as Record<string,string|undefined>;
const cache=resolveRemoteCacheV1(environment as never,{root:workspace}),fetcher=remoteCacheFetchV1({...environment,...cache!.environment} as never,{retryRefused:false,root:workspace});
const status=await (await fetcher(cache!.contract.endpoint+"/status")).json() as {startedAt:string;fleet?:{signatures?:unknown;denied?:unknown}};
console.log(JSON.stringify({startedAt:status.startedAt,signatures:status.fleet?.signatures??null,denied:status.fleet?.denied}));
