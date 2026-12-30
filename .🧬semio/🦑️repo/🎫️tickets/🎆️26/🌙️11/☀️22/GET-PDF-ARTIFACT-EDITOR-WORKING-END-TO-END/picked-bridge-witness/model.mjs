import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
const cases=JSON.parse(await readFile(new URL('./cases.json',import.meta.url),'utf8'));
const identity={operation:31,generation:7,instance:4,document:'pdf',revision:'ab'.repeat(32),target:'picked',source:'source-a'};
for(const example of cases){
  const pages=[Uint8Array.from({length:4096},(_,i)=>i%251),Uint8Array.from({length:113},(_,i)=>(i+3)%251)];
  const first=pages[0].buffer, owner={pages,identity};
  let slot='input',cancelled=false,published=false,retirements=0,moves=0,frontier=0;
  const same=live=>Object.keys(identity).every(key=>identity[key]===live[key]);
  for(const [command,want,held] of example.steps){
    const [op,alter]=command.split('-');
    const live={...identity};if(alter&&alter!=='denied')live[alter]='mismatch';
    let actual;
    if(op==='cancel'){cancelled=true;actual='cancelled';}
    else if(op==='retire'){
      if(slot==='none')actual='already';
      else if(alter==='denied')actual='denied';
      else{slot='none';retirements++;actual='retired';}
    } else if(cancelled)actual='cancelled';
    else if(!same(live)){cancelled=true;actual='stale';}
    else if(alter==='denied')actual='denied';
    else if(op==='donate'&&slot==='input'){slot='bridge';moves++;actual='moved';}
    else if(op==='admit'&&slot==='bridge'){slot='decoder';moves++;actual='moved';}
    else if(op==='turn'&&slot==='decoder'){
      assert.equal(owner.pages,pages);assert.equal(owner.pages[0].buffer,first);
      const offsets=[0,4095,4096,4208];
      for(const at of offsets){const part=pages[Math.floor(at/4096)].subarray(at%4096);assert.equal(part[0],at<4096?at%251:(at-4096+3)%251);assert.equal(part.buffer,pages[Math.floor(at/4096)].buffer);}
      frontier++;actual='progress';
    }else if(op==='publish'&&slot==='decoder'){published=true;actual='published';}
    else throw Error(example.name+': invalid '+command+' at '+slot);
    assert.equal(actual,want,example.name+' '+command);assert.equal(slot,held,example.name+' '+command);
    assert.ok(retirements<=1&&moves<=2);if(cancelled)assert.equal(published,false);
  }
}
console.log(cases.length+' neutral custody/identity/cancellation vectors passed; borrowed page-edge views preserved backing');
