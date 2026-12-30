export type Identity = Readonly<{job:string; instance:string; document:string; operation:string; generation:string; revision:string}>;
export type Event = {kind:'start'; id:Identity; pages:number} | {kind:'page'; id:Identity; page:number; offset:number; data:Uint8Array; last:boolean; grant:number} | {kind:'finish'|'cancel'; id:Identity} | {kind:'replace'; generation:string; revision:string};
type State = 'new'|'open'|'failed'|'cancelled'|'published';
const same = (a:Identity,b:Identity) => a.job===b.job && a.instance===b.instance && a.document===b.document && a.operation===b.operation && a.generation===b.generation && a.revision===b.revision;
const valid = (a:Identity) => [a.job,a.instance,a.document,a.operation].every(x=>typeof x==='string' && x.length>0) && /^(0|[1-9][0-9]*)$/.test(a.generation) && BigInt(a.generation)<=18446744073709551615n && /^[a-f0-9]{64}$/.test(a.revision);
export class PrintSpool {
  state:State='new'; owner:Identity|null=null; live:Identity; pages:number=0; nextPage:number=0; offset:number=0; chunks:Uint8Array[][]=[]; result:string|null=null; copied:number=0;
  readonly maxChunk:number; constructor(live:Identity,maxChunk:number){this.live=live;this.maxChunk=maxChunk;}
  step(e:Event):'ok'|'pending'|'rejected' {
    if(e.kind==='replace'){this.live={...this.live,generation:e.generation,revision:e.revision};return 'ok';}
    if(this.state==='published'||this.state==='cancelled'||this.state==='failed')return 'rejected';
    if(e.kind==='start'){
      if(this.state!=='new'||!valid(e.id)||!same(e.id,this.live)||!Number.isSafeInteger(e.pages)||e.pages<1){this.state='failed';return 'rejected';}
      this.owner=e.id;this.pages=e.pages;this.state='open';return 'ok';
    }
    if(this.state!=='open'||!this.owner||!same(e.id,this.owner)){this.state='failed';return 'rejected';}
    if(e.kind==='cancel'){this.state='cancelled';this.chunks=[];return 'ok';}
    if(!same(this.owner,this.live)){this.state='failed';return 'rejected';}
    if(e.kind==='finish'){
      if(this.nextPage!==this.pages||this.offset!==0){this.state='failed';return 'rejected';}
      this.result=this.chunks.map(parts=>Buffer.concat(parts).toString('utf8')).join('|');this.state='published';return 'ok';
    }
    const size=e.data.byteLength;
    if(!Number.isSafeInteger(e.page)||!Number.isSafeInteger(e.offset)||!Number.isSafeInteger(e.grant)||e.grant<0||size===0||size>this.maxChunk||e.page!==this.nextPage||e.page>=this.pages||e.offset!==this.offset){this.state='failed';return 'rejected';}
    if(size>e.grant)return 'pending';
    const bytes=Buffer.from(e.data);
    (this.chunks[e.page]??=[]).push(bytes);this.copied+=size;this.offset+=size;
    if(e.last){this.nextPage++;this.offset=0;}return 'ok';
  }
}
