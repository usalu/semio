import {createHash} from 'node:crypto';
export function validateCommentsPagination(locale, value) {
 const fail=()=>false; if(!['en','de'].includes(locale)||!Array.isArray(value)||value.length!==2)return fail();
 const [row,consoleRow]=value,d=row?.evidence;
 if(row?.step!==locale+': comments pagination and page reanchor'||row.pass!==true||!d||d.phase!=='complete'||d.error!==''||d.opened!==true||d.selected!==true||d.selectedText!=='Comment 0 83'||!d.fixture||!(/^[a-f0-9]{64}$/u).test(d.fixture.sha256)||!Number.isSafeInteger(d.fixture.bytes)||d.fixture.bytes<=0||d.fixture.pages!==2||d.fixture.count!==84||d.fixture.slot83!==167||JSON.stringify(d.fixture.readers)!==JSON.stringify(['pypdf','pymupdf']))return fail();
 const ranges=[[0,39],[40,79],[80,83],[40,79],[44,83]];
 if(!Array.isArray(d.windows)||d.windows.length!==ranges.length)return fail();
 for(let i=0;i<ranges.length;i++){const [a,b]=ranges[i],w=d.windows[i];if(!w||w.first!==a||w.last!==b||w.count!==b-a+1||w.firstText!=='Comment 0 '+a||w.lastText!=='Comment 0 '+b||w.summary!==((locale==='en'?'Comments':'Kommentare')+': 84 · '+(a+1)+'–'+(b+1)))return fail();}
 return d.firstPreviousDisabled===true&&d.lastNextDisabled===true&&d.page2===true&&consoleRow?.step===locale+' comments pagination: no console errors beyond known noise'&&consoleRow.pass===true&&Array.isArray(consoleRow.evidence?.faults)&&consoleRow.evidence.faults.length===0;
}

export function validateCommentsPaginationFixture(locale, rows, bytes) {
 if (!Array.isArray(rows) || !((rows.length === 2 && validateCommentsPagination(locale, rows)) || (rows.length === 4 && validateCommentsPagination('en', rows.slice(0, 2)) && validateCommentsPagination('de', rows.slice(2, 4))))) return false;
 const row = rows.find(row => row.step === locale + ': comments pagination and page reanchor');
 return !!row && row.evidence.fixture.bytes === bytes.length && row.evidence.fixture.sha256 === createHash('sha256').update(bytes).digest('hex');
}
