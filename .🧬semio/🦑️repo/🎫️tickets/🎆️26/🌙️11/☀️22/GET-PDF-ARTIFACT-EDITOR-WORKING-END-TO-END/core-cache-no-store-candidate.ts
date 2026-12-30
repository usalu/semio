export function hasNoStore(header:string|null):boolean {
 if(!header)return false;
 let start=0,quoted=false,escaped=false;
 for(let i=0;i<=header.length;i++){
  const ch=header[i];
  if(i===header.length||(ch===','&&!quoted)){
   const item=header.slice(start,i).trim(),eq=item.indexOf('=');
   if((eq<0?item:item.slice(0,eq)).trim().toLowerCase()==='no-store')return true;
   start=i+1;continue;
  }
  if(escaped){escaped=false;continue;}
  if(quoted&&ch==='\\'){escaped=true;continue;}
  if(ch==='"')quoted=!quoted;
 }
 return false;
}
