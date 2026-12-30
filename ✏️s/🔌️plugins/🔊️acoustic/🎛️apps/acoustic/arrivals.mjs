import { csvIdentifier } from "./csv.mjs";
export function createArrivalTransport({onTick=()=>{},onEnd=()=>{}, AudioContextClass=globalThis.AudioContext||globalThis.webkitAudioContext, requestFrame=globalThis.requestAnimationFrame, cancelFrame=globalThis.cancelAnimationFrame}={}) {
  let context, paths=[], duration=0, position=0, startAt=0, playing=false, wanted=false, voices=[], frame, revision=0, key='';
  function disconnect(voice){voice.osc.onended=null;voice.osc.disconnect();voice.gain.disconnect()}
  function stopVoices(){for(const voice of voices){voice.osc.onended=null;try{voice.osc.stop()}catch{}disconnect(voice)}voices=[]}
  const current=()=>playing?Math.min(duration,Math.max(position,position+(context.currentTime-startAt))):position;
  function tick(){if(!playing)return;const value=current();onTick(value,duration);if(value>=duration){playing=false;wanted=false;position=duration;stopVoices();onEnd();return}frame=requestFrame?.(tick)}
  function setPair(pair){
    const next=pair?[pair.direct,...pair.reflections].map(p=>({delay:p.delay,energy:p.energy})):[];
    const signature=JSON.stringify(next);if(signature===key)return;
    pause();key=signature;paths=next;duration=paths.length?Math.max(...paths.map(p=>p.delay))+.025:0;position=0;onTick(position,duration);
  }
  function pause(){revision++;wanted=false;if(playing)position=current();playing=false;stopVoices();if(frame!==undefined)cancelFrame?.(frame);frame=undefined}
  async function play(){
    if(!paths.length)return false;
    const token=++revision;wanted=true;
    try {
      if(!context){if(!AudioContextClass)throw new Error('Web Audio unavailable');context=new AudioContextClass()}
      await context.resume();if(token!==revision)return false;
      if(context.state && context.state!=='running')throw new Error('Web Audio is not running');
      if(position>=duration)position=0;
      stopVoices();playing=true;startAt=context.currentTime+.04;
      const total=Math.max(paths.reduce((sum,p)=>sum+Math.sqrt(Math.max(0,p.energy)),0),1e-20);
      for(const path of paths){
        if(path.delay<position||!(path.energy>0))continue;
        const when=startAt+path.delay-position,osc=context.createOscillator(),gain=context.createGain(),level=.18*Math.sqrt(path.energy)/total,voice={osc,gain};
        osc.frequency.value=900;gain.gain.setValueAtTime(0,when);gain.gain.linearRampToValueAtTime(level,when+.001);gain.gain.exponentialRampToValueAtTime(.00001,when+.008);
        osc.connect(gain).connect(context.destination);voices.push(voice);
        osc.onended=()=>{const index=voices.indexOf(voice);if(index>=0){voices.splice(index,1);disconnect(voice)}};
        osc.start(when);osc.stop(when+.009);
      }
      tick();return true;
    } catch(error){if(token!==revision)return false;wanted=false;playing=false;stopVoices();throw error}
  }
  async function seek(value){const resume=wanted;pause();position=Math.max(0,Math.min(duration,Number(value)||0));onTick(position,duration);if(resume)await play()}
  function dispose(){pause();if(context)void context.close().catch(()=>{})}
  return {setPair,play,pause,seek,dispose,get playing(){return wanted},get position(){return current()},get duration(){return duration}};
}

export function arrivalCsv(pair, frequencies) {
  const rows = [
    ['source', 'listener', 'path', 'reflection order', 'ordered surfaces', 'arrival time (ms)', 'distance (m)', 'relative energy', ...frequencies.map(f => 'energy '+f+' Hz (relative)')],
    ...[pair.direct,...pair.reflections].map((path,index)=>[csvIdentifier(pair.sourceId),csvIdentifier(pair.receiverId),index?'reflection':'direct',path.order,path.boundaries.join(' > '),path.delay*1000,path.distance,path.energy,...path.bands]),
  ];
  return rows.map(row=>row.map(value=>'"'+(typeof value==='string'||Number.isFinite(value)?String(value).replaceAll('"','""'):'')+'"').join(',')).join('\r\n');
}
