import {createHash} from 'node:crypto';
const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
export function validatePacedExport(locale,rows){
 if(!['en','de'].includes(locale)||!Array.isArray(rows)||rows.length!==2)return false;const [row,consoleRow]=rows,e=row?.evidence;
 if(row?.step!==locale+': paced text and image exports'||row.pass!==true||e?.phase!=='complete'||e.error!==''||e.opened!==true||e.textName!=='document.txt'||e.imageName!==(locale==='en'?'images.zip':'bilder.zip'))return false;
 if(!e.fixture||e.fixture.pages!==3||!same(e.fixture.texts,['First page','','Third page'])||!same(e.fixture.images,[['red','blue','red'],[],['blue','green','red']])||!same(e.fixture.readers,['pypdf','pymupdf']))return false;
 if(!e.text||e.text.utf8!=='First page\n\f\n\fThird page\n'||!same(e.text.pages,[0,1,2]))return false;
 if(!e.images||!same(e.images.entries,[{name:'image-1-page-1.png',colour:'red'},{name:'image-2-page-1.png',colour:'blue'},{name:'image-3-page-3.png',colour:'green'}]))return false;
 const expected = Buffer.from(e.text.utf8, "utf8");
 if (e.text.bytes !== expected.length || e.text.sha256 !== sha(expected)) return false;
 if (!["fixture", "text", "images"].every(key => {
   const proof = e[key];
   return Number.isSafeInteger(proof.bytes) && proof.bytes > 0 && /^[a-f0-9]{64}$/u.test(proof.sha256);
 })) return false;
 return consoleRow?.step===locale+' paced export: no console errors beyond known noise'&&consoleRow.pass===true&&Array.isArray(consoleRow.evidence?.faults)&&consoleRow.evidence.faults.length===0;
}

export function validPacedExport(locale, rows, files) {
  if (!validatePacedExport(locale, rows) || !files) return false;
  const { evidence } = rows[0];
  return ["fixture", "text", "images"].every(key => {
    const bytes = files[key];
    return bytes && bytes.length === evidence[key].bytes && sha(bytes) === evidence[key].sha256;
  });
}
