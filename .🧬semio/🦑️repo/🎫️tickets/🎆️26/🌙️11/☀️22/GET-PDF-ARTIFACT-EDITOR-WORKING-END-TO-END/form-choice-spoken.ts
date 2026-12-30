import type {Page} from 'playwright';
/** 🗣️ Reads a choice by its accessible name and its actual ARIA state/description. */
async function readChoices(page:Page, names:string[], selected:number[], mode:'radio'|'multiple', locale:'en'|'de'){
 const result=[];for(let i=0;i<names.length;i++){const row=page.locator('[id="pdf.object"]').getByRole('treeitem',{name:names[i],exact:true});if(await row.count()!==1)throw Error('choice accessible name missing or ambiguous: '+names[i]);const expected=selected.includes(i);const state=await row.getAttribute('aria-selected');const describedby=await row.getAttribute('aria-describedby');let description='';if(describedby){description=await row.evaluate((node,ids)=>ids.split(/\s+/).map(id=>node.ownerDocument.getElementById(id)?.textContent?.trim()??'').join(' '),describedby)}
 if(mode==='radio'){if(state!==String(expected))throw Error('radio state not exposed: '+names[i])}else{const wanted=locale==='en'?(expected?'Selected':'Not selected'):(expected?'Ausgewählt':'Nicht ausgewählt');if(description!==wanted)throw Error('choice description not associated: '+names[i]+' '+description)}
 result.push({name:names[i],selected:expected,mechanism:mode==='radio'?'aria-selected':'aria-describedby',value:mode==='radio'?state:description})}return result
}

export async function spokenChoices(page:Page,names:string[],selected:number[],mode:'radio'|'multiple',locale:'en'|'de'){
 const deadline=Date.now()+15000;let last:unknown;while(Date.now()<deadline){try{return await readChoices(page,names,selected,mode,locale)}catch(error){last=error;await page.waitForTimeout(200)}}throw last;
}
