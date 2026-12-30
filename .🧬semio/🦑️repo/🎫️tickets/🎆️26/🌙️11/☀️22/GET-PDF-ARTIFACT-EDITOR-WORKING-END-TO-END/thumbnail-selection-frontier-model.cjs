class SelectionFrontier {
  constructor(ids,count){this.ids=ids;this.count=count;this.phase="collect";this.index=0;this.page=0;this.selected=new Map();this.result=[];this.published=null;}
  turn({work,capacity,release,cancel=false}){
    if(cancel&&this.phase!=="closed"&&this.phase!=="retire")this.phase="retire";
    while(work>0){
      if(this.phase==="collect"){
        if(this.index===this.ids.length){this.phase="order";continue;}
        const m=/^p([0-9]+):paper$/.exec(this.ids[this.index]),n=m?Number(m[1]):-1,valid=Number.isSafeInteger(n)&&n>=0&&n<this.count;
        if(valid&&!this.selected.has(n)){if(capacity===0)break;capacity--;this.selected.set(n,true);}
        this.index++;work--;continue;
      }
      if(this.phase==="order"){
        if(this.page===this.count){this.published=this.result;this.result=[];this.phase="retire";continue;}
        if(this.selected.has(this.page)){if(capacity===0)break;capacity--;this.result.push(this.page);}
        this.page++;work--;continue;
      }
      if(this.phase==="retire"){
        if(this.selected.size===0&&this.result.length===0){this.phase="closed";break;}
        if(release===0)break;
        if(this.result.length)this.result.pop();else this.selected.delete(this.selected.keys().next().value);release--;work--;continue;
      }
      break;
    }
    return {phase:this.phase,live:this.selected.size,usedWork:work};
  }
}
module.exports={SelectionFrontier};
