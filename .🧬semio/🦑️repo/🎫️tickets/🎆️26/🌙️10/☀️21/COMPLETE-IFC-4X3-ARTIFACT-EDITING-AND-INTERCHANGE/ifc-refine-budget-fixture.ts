export function duplicateSlab(input:string,count=2):string {
 if(!Number.isInteger(count)||count<1||count>10)throw Error('bounded slab count required');
 const rows=new Map([...input.matchAll(/^#(\d+)\s*=.*;$/gm)].map(m=>[Number(m[1]),m[0]]));
 const ids=[303,325,336,328,339],copies:string[]=[];
 for(let copy=1;copy<count;copy++)for(const [index,id] of ids.entries()){
  let row=rows.get(id);if(!row)throw Error('missing source row '+id);
  const offset=copy*1000,guid='0'+(copy*ids.length+index+1).toString(36).toUpperCase().padStart(21,'0');
  row=row.replace(new RegExp('^#'+id+'\\s*='),'#'+(id+offset)+'=').replace(/'[^']*'/,"'"+guid+"'");
  if(id===328||id===339)row=row.replace('#303,','#'+(303+offset)+',').replace(id===328?'#325)':'#336)','#'+((id===328?325:336)+offset)+')');
  copies.push(row);
 }
 return input.replace(/ENDSEC;\s*END-ISO-10303-21;/,copies.join('\n')+'\nENDSEC;\nEND-ISO-10303-21;');
}
