const {escrowDebitJournalSource}=await import(new URL(process.argv[2]??"./🗑️generated/escrow-worker-minified.mjs",import.meta.url));
const {Journal,decode,apply}=new Function(`${escrowDebitJournalSource()};return {Journal:EscrowDebitJournal,decode:decodeEscrowSnapshot,apply:applyEscrowDebit}`)();
const amount=copy=>({items:0,copy,work:0,release:0,capacity:0});
const journal=new Journal();journal.issue("1",amount(10));const result=journal.receiveFunded("1",amount(3),{source:["1","2","3"],revision:"1",acknowledged:"0",rows:[]},amount(10),amount(10));if(apply(amount(10),amount(10),result.debit).copy!==7||result.remaining.copy!==7)throw Error("minified worker debit differs");
const bytes=new Uint8Array(48),view=new DataView(bytes.buffer);bytes.set([83,82,69,49]);[1n,2n,3n,9007199254740992n,9007199254740991n].forEach((value,i)=>view.setBigUint64(8+i*8,value,true));if(decode(bytes).revision!=="9007199254740992")throw Error("minified worker revision differs");
