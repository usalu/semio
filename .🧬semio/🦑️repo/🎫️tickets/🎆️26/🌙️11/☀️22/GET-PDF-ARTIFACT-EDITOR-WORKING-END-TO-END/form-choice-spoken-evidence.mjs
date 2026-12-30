export function validSpoken(rows,names,selected,mode,locale){
 if(!Array.isArray(rows)||rows.length!==names.length)return false;
 return rows.every((row,i)=>{const expected=selected.includes(i),value=mode==='radio'?String(expected):locale==='en'?(expected?'Selected':'Not selected'):(expected?'Ausgewählt':'Nicht ausgewählt');return row?.name===names[i]&&row.selected===expected&&row.mechanism===(mode==='radio'?'aria-selected':'aria-describedby')&&row.value===value});
}
