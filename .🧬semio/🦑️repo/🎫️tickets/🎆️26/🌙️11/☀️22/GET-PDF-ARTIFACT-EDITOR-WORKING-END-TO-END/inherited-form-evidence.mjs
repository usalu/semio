import {createHash} from 'node:crypto';
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
function proof(p,value){return p&&/^[a-f0-9]{64}$/u.test(p.sha256)&&Number.isSafeInteger(p.bytes)&&p.bytes>0&&p.pages===1&&JSON.stringify(p.readers)===JSON.stringify(['pypdf','pymupdf'])&&JSON.stringify(p.widgets)===JSON.stringify([{slot:0,name:'parent.locked',flags:1,value:'Locked original'},{slot:1,name:'parent.editable',flags:0,value}]);}
export function validateInheritedForm(locale,rows){
 if(!['en','de'].includes(locale)||!Array.isArray(rows)||rows.length!==2)return false;
 const [row,consoleRow]=rows,e=row?.evidence,label=locale==='en'?'Field value (read only)':'Feldwert (schreibgeschützt)';
 const locked={identity:'p0:a0',label,value:'Locked original',editable:false};
 if(row?.step!==locale+': inherited form flags save and reopen'||row.pass!==true||e?.phase!=='complete'||e.error!==''||e.reopened!==true||JSON.stringify(e.readOnly)!==JSON.stringify(locked)||JSON.stringify(e.readOnlyAfter)!==JSON.stringify(locked)||JSON.stringify(e.editable)!==JSON.stringify({identity:'p0:a1',initial:'Editable original',editable:true})||JSON.stringify(e.editableAfter)!==JSON.stringify({identity:'p0:a1',value:'Edited sibling',editable:true}))return false;
 if(!proof(e.fixture,'Editable original')||!proof(e.saved,'Edited sibling')||!proof(e.resaved,'Edited sibling')||e.fixture.sha256===e.saved.sha256)return false;
 return consoleRow?.step===locale+' inherited form: no console errors beyond known noise'&&consoleRow.pass===true&&Array.isArray(consoleRow.evidence?.faults)&&consoleRow.evidence.faults.length===0;
}

export function validInheritedForm(locale, rows, files) {
  if (!validateInheritedForm(locale, rows) || !files) return false;
  const { evidence } = rows[0];
  return ["fixture", "saved", "resaved"].every(key => {
    const bytes = files[key];
    return bytes && bytes.length === evidence[key].bytes && sha(bytes) === evidence[key].sha256;
  });
}
