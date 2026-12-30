import test from 'node:test';
import assert from 'node:assert/strict';
import {createArrivalTransport} from './arrivals.mjs';

test('arrival transport schedules geometric pulses, seeks and pauses against audio time',async()=>{
 let context, tick, update, ended=false;
 class FakeContext {
  constructor(){context=this;this.currentTime=0;this.destination={};this.scheduled=[]}
  async resume(){}
  createOscillator(){const oscillator={frequency:{value:0},connect:node=>node,start:when=>this.scheduled.push(when),stop(){},disconnect(){}};return oscillator}
  createGain(){return {gain:{setValueAtTime(){},linearRampToValueAtTime(){},exponentialRampToValueAtTime(){}},connect:()=>this.destination,disconnect(){}}}
  async close(){}
 }
 const transport=createArrivalTransport({AudioContextClass:FakeContext,requestFrame:fn=>(tick=fn,1),cancelFrame:()=>{},onTick:(t,d)=>update=[t,d],onEnd:()=>ended=true});
 const pair={direct:{delay:.01,energy:1},reflections:[{delay:.03,energy:.25}]};
 transport.setPair(pair);
 assert.equal(transport.duration,.055);
 await transport.play();
 assert.deepEqual(context.scheduled,[.05,.07]);
 context.currentTime=.06;tick();assert.ok(Math.abs(update[0]-.02)<1e-10);
 await transport.seek(.025);assert.ok(Math.abs(transport.position-.025)<1e-10);
 assert.equal(context.scheduled.length,3);
 context.currentTime=.2;tick();assert.equal(ended,true);assert.equal(transport.playing,false);
 await transport.seek(.01);await transport.play();transport.pause();assert.equal(transport.playing,false);
 transport.setPair({direct:{delay:.02,energy:1},reflections:[]});assert.equal(transport.position,0);
});

test('silent paths are skipped and rapid seeks preserve latest pending play intent',async()=>{
 let context;
 class FakeContext {
  constructor(){context=this;this.currentTime=2;this.state='suspended';this.resolvers=[];this.oscillators=[];this.gains=[];this.destination={}}
  resume(){return new Promise(resolve=>this.resolvers.push(()=>{this.state='running';resolve()}))}
  createOscillator(){const osc={frequency:{},connect:node=>node,start:t=>osc.time=t,stop(){},disconnect(){osc.disconnected=true}};this.oscillators.push(osc);return osc}
  createGain(){const gain={gain:{setValueAtTime(){},linearRampToValueAtTime(){},exponentialRampToValueAtTime(){}},connect:()=>this.destination,disconnect(){gain.disconnected=true}};this.gains.push(gain);return gain}
  async close(){}
 }
 const transport=createArrivalTransport({AudioContextClass:FakeContext,requestFrame:()=>1,cancelFrame:()=>{}});
 transport.setPair({direct:{delay:.01,energy:1},reflections:[{delay:.04,energy:0},{delay:.05,energy:.5}]});
 const first=transport.play(),second=transport.seek(.015),third=transport.seek(.035);
 assert.equal(transport.playing,true);
 context.resolvers[0]();context.resolvers[1]();context.resolvers[2]();
 await Promise.all([first,second,third]);
 assert.equal(context.oscillators.length,1);
 assert.ok(Math.abs(context.oscillators[0].time-2.055)<1e-10);
 assert.ok(Math.abs(transport.duration-.075)<1e-10);
 transport.pause();
 assert.equal(context.oscillators[0].disconnected,true);
 assert.equal(context.gains[0].disconnected,true);
 assert.equal(transport.playing,false);
});
