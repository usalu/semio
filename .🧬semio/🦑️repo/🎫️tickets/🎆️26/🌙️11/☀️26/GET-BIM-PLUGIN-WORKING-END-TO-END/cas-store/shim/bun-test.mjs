import assert from"node:assert/strict";
const tests=[];let ran=false;
export const test=(name,fn)=>{tests.push({name,fn});if(!ran){ran=true;setImmediate(async()=>{let failed=0;for(const t of tests){try{await t.fn();console.log("pass",t.name.slice(0,100));}catch(error){failed++;console.log("FAIL",t.name.slice(0,100),"\n",error?.message??error);}}console.log(tests.length-failed+" pass, "+failed+" fail");process.exit(failed?1:0);});}};
export const afterAll=fn=>{process.on("exit",()=>{try{fn();}catch{}});};
const same=(a,b)=>{try{assert.deepStrictEqual(JSON.parse(JSON.stringify(a)),JSON.parse(JSON.stringify(b)));return true;}catch{return false;}};
const matcher=(value,negate,label)=>{
 const check=(ok,what)=>{if(negate?ok:!ok)throw Error((label?label+": ":"")+"expected "+JSON.stringify(value)+(negate?" not ":" ")+what);};
 return{toBe:x=>check(Object.is(value,x),"to be "+JSON.stringify(x)),toEqual:x=>check(same(value,x),"to equal "+JSON.stringify(x)),toBeGreaterThan:x=>check(value>x,"> "+x),toBeLessThan:x=>check(value<x,"< "+x),toContain:x=>check(value.includes(x),"to contain "+JSON.stringify(x)),toBeDefined:()=>check(value!==undefined,"defined"),toBeUndefined:()=>check(value===undefined,"undefined"),toMatchObject:x=>check(Object.entries(x).every(([k,v])=>same(value[k],v)),"to match "+JSON.stringify(x)),toThrow:()=>{let t=false;try{value();}catch{t=true;}check(t,"to throw");}};
};
export const expect=(value,label)=>({...matcher(value,false,label),not:matcher(value,true,label)});
