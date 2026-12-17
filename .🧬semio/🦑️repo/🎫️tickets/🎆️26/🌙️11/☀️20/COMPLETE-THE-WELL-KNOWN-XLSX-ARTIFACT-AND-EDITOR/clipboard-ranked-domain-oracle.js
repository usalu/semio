function test(){
const domains=['cells','worksheets'];let seed=23;const next=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed};
for(let run=0;run<2000;run++){let names=new Set();for(let n=0;n<run%100;n++)names.add(String.fromCharCode(97+next()%26).repeat(next()%30));if(run%3===0)names.add(domains[run%2]);let sorted=[...names].sort();let target=domains[run%2],lo=0,hi=sorted.length,offset=0,found=null,steps=0;while(lo<hi){if(++steps>10000)throw Error('not bounded');let mid=lo+Math.floor((hi-lo)/2),key=sorted[mid],a=offset<key.length?key.charCodeAt(offset):-1,b=offset<target.length?target.charCodeAt(offset):-1;if(a<b){lo=mid+1;offset=0}else if(a>b){hi=mid;offset=0}else if(a>=0)offset++;else{found=mid;break}}let expected=sorted.indexOf(target);if((found===null?-1:found)!==expected)throw Error(JSON.stringify({sorted,target,found,expected}));let bound=(Math.ceil(Math.log2(sorted.length+1))+1)*(target.length+1);if(steps>bound)throw Error('comparison bound');}
return 2000;
}
if(test()!==2000)throw Error('wrong count');
