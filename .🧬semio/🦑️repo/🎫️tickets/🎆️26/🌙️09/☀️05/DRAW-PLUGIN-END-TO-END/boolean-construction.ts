type Request={op:"birth"|"recover"|"close";source:string;index:string;route:string;work:number;capacity:number};
type Phase="empty"|"live"|"closed";
export class Construction {
 private phase:Phase="empty";
 private pending:string|null=null;
 private claims=0;
 constructor(private readonly source:string,private readonly index:string,private readonly work:number,private readonly capacity:number,private readonly closeWork:number){}
 step(request:Request):boolean {
  if(request.source!==this.source||request.index!==this.index)return false;
  if(request.op==="birth"){
   if(this.phase!=="empty"||this.pending!==null||request.work<this.work||request.capacity<this.capacity)return false;
   this.phase="live";this.pending=request.route;this.claims++;return true;
  }
  if(request.op==="recover"){
   if(this.phase!=="live"||this.pending===null||this.pending!==request.route)return false;
   this.pending=null;return true;
  }
  if(this.phase!=="live"||this.pending!==null||request.work<this.closeWork)return false;
  this.phase="closed";return true;
 }
 view():[Phase,string|null,number]{return [this.phase,this.pending,this.claims]}
}
