/** 🔮️ Discovers queued owners ahead of the admission frontier. The frontier takes the same promise whether a speculative flight is running or already finished. A successful take retains only its question's identity so the frontier can release its facts without prefetching that question again.
 * @see ../🟦️.ts `closeBuildOwnerAdmissionV1` */
export function createDiscoveryAheadV1<Request,Facts>(input:{readonly key:(request:Request)=>string;readonly start:(request:Request)=>Promise<Facts>;readonly width:()=>number}){
  const flights=new Map<string,Promise<Facts>>(),consumed=new Set<string>();let running=0;
  const launch=(request:Request,key:string):Promise<Facts>=>{running++;const flight=input.start(request),done=()=>{running--;};flights.set(key,flight);flight.then(done,done);return flight;};
  const ahead=(requests:readonly Request[],follow?:(request:Request,facts:Facts)=>readonly Request[]):number=>{
    let started=0;
    for(const request of requests){
      if(running>=input.width())break;
      const key=input.key(request);
      if(flights.has(key)||consumed.has(key))continue;
      launch(request,key).then(facts=>{if(follow!==undefined)ahead(follow(request,facts),follow);},()=>undefined);started++;
    }
    return started;
  };
  return Object.freeze({
    take(request:Request):Promise<Facts>{
      const key=input.key(request),flight=flights.get(key)??launch(request,key);
      void flight.then(()=>{if(flights.get(key)===flight){flights.delete(key);consumed.add(key);}},()=>undefined);
      return flight;
    },
    ahead,
    get running():number{return running;},
    get retained():number{return flights.size;},
  });
}
