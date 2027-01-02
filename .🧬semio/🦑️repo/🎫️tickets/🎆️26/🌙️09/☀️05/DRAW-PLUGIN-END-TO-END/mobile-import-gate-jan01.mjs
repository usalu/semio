/** 🧪️ Holds only the second bounded slice of the selected acceptance fixture. */
export function installMobileImportGateV1() {
  const slice=Blob.prototype.slice;
  let release;
  const hold=new Promise(resolve=>{release=resolve;});
  const state={held:0,slices:[],reads:[],target:0,released:false,release:()=>{state.released=true;release();}};
  Object.defineProperty(globalThis,"__mobileImportGate",{value:state});
  for(const name of ["readAsDataURL","readAsArrayBuffer","readAsText"]){
    const read=FileReader.prototype[name];
    FileReader.prototype[name]=function(blob){if(state.reads.length<30)state.reads.push({method:name,name:blob?.name,size:blob?.size});return read.call(this,blob);};
  }
  const arrayBuffer=Blob.prototype.arrayBuffer;
  Blob.prototype.arrayBuffer=function(){if(state.reads.length<30)state.reads.push({method:"arrayBuffer",name:this.name,size:this.size});return arrayBuffer.call(this);};
  Blob.prototype.slice=function(start,end,type){
    const blob=slice.call(this,start,end,type);
    if(state.slices.length<30)state.slices.push({name:this.name,start,end,size:this.size});
    if(this.size!==state.target||start<1_048_576)return blob;
    state.held++;
    return {arrayBuffer:async()=>{await hold;return blob.arrayBuffer();}};
  };
}
