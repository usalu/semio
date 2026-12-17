//! Ticket-only model. JavaScript Map and Array storage are not funded; do not integrate.
export type Grant = { work: number; capacity: number; copy: number; release: number };
export type Receipt = { work: number; capacity: number; copy: number; release: number };
const PAGE=64, CHUNK=64;
type Page = { seen: Uint8Array; coverage: Uint8Array };
export class SparseWand {
  readonly pages = new Map<number,Page>();
  readonly queue = new Map<number,Uint32Array>();
  readonly totals: Receipt = {work:0,capacity:0,copy:0,release:0};
  readonly target: Uint8Array;
  head=0; tail=0; current=-1; neighbor=0; phase: "seed"|"pop"|"neighbors"|"done"|"close"|"closed"="seed";
  constructor(readonly pixels: Uint8Array, readonly width:number, readonly height:number, readonly seed:number, readonly tolerance:number) {
    if(pixels.length!==width*height*4 || seed<0 || seed>=width*height) throw Error("bad frame");
    this.target=pixels.slice(seed*4,seed*4+4);
  }
  advance(grant: Grant): Receipt {
    const r:Receipt={work:0,capacity:0,copy:0,release:0};
    const pay=(work:number,capacity:number,copy:number,release=0)=>{
      if(r.work+work>grant.work || r.capacity+capacity>grant.capacity || r.copy+copy>grant.copy || r.release+release>grant.release) return false;
      r.work+=work;r.capacity+=capacity;r.copy+=copy;r.release+=release;return true;
    };
    const enqueue=(i:number)=>{
      const pageKey=Math.floor(i/PAGE), off=i%PAGE, qKey=Math.floor(this.tail/CHUNK);
      let page=this.pages.get(pageKey), chunk=this.queue.get(qKey);
      if(page && (page.seen[off>>3]&(1<<(off&7)))) return pay(1,0,0);
      const cap=(!page?PAGE+PAGE/8:0)+(!chunk?CHUNK*4:0);
      if(!pay(1,cap,5))return false;
      if(!page){page={seen:new Uint8Array(PAGE/8),coverage:new Uint8Array(PAGE)};this.pages.set(pageKey,page);}
      if(!chunk){chunk=new Uint32Array(CHUNK);this.queue.set(qKey,chunk);}
      page.seen[off>>3]|=1<<(off&7);chunk[this.tail%CHUNK]=i;this.tail++;return true;
    };
    while(true){
      if(this.phase==="seed"){if(!enqueue(this.seed))break;this.phase="pop";continue;}
      if(this.phase==="pop"){
        if(this.head===this.tail){this.phase="done";break;}
        if(!pay(1,0,1))break;
        let i=this.queue.get(Math.floor(this.head/CHUNK))![this.head%CHUNK];this.head++;
        let match=true;for(let c=0;c<4;c++)if(Math.abs(this.pixels[i*4+c]-this.target[c])>this.tolerance)match=false;
        if(!match)continue;
        this.pages.get(Math.floor(i/PAGE))!.coverage[i%PAGE]=255;this.current=i;this.neighbor=0;this.phase="neighbors";continue;
      }
      if(this.phase==="neighbors"){
        if(this.neighbor===4){this.phase="pop";continue;}
        const i=this.current,x=i%this.width,n=[i-1,i+1,i-this.width,i+this.width][this.neighbor];
        const inside=[x>0,x+1<this.width,i>=this.width,i+this.width<this.width*this.height][this.neighbor];
        if(inside){if(!enqueue(n))break;}else if(!pay(1,0,0))break;
        this.neighbor++;continue;
      }
      break;
    }
    for(const k of Object.keys(r) as (keyof Receipt)[])this.totals[k]+=r[k];return r;
  }
  cancel(){if(this.phase!=="closed")this.phase="close";}
  close(grant:Grant):Receipt {
    if(this.phase!=="close")throw Error("not closing");const r:Receipt={work:0,capacity:0,copy:0,release:0};
    while(r.work<grant.work){let page=this.pages.keys().next();let queue=this.queue.keys().next();
      if(page.done&&queue.done){this.phase="closed";break;}
      const bytes=page.done?CHUNK*4:PAGE+PAGE/8;
      if(r.release+bytes>grant.release||r.copy+8>grant.copy)break;
      if(!page.done)this.pages.delete(page.value);else this.queue.delete(queue.value);
      r.work++;r.copy+=8;r.release+=bytes;
    }
    for(const k of Object.keys(r) as (keyof Receipt)[])this.totals[k]+=r[k];return r;
  }
  coverage():Uint8Array {if(this.phase!=="done")throw Error("not complete");const out=new Uint8Array(this.width*this.height);for(const [index,page] of this.pages)out.set(page.coverage.subarray(0,Math.min(PAGE,out.length-index*PAGE)),index*PAGE);return out;}
}
