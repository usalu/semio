const actor=await import(new URL(process.argv[2],import.meta.url));
const escrow=await import(new URL(process.argv[3],import.meta.url));
const decode=new Function(`${escrow.escrowDebitJournalSource()};${actor.actorReceiptDecoderSource()};return decodeActorReceiptWithEscrow`)();
const memory=new Uint8Array(512),view=new DataView(memory.buffer);memory.set([83,65,67,51,2,1,0,0],32);view.setBigUint64(32+8+12*8,5772n,true);view.setUint32(32+136,256,true);view.setUint32(32+140,48,true);memory.set([83,82,69,49],256);[1n,2n,3n,1n,0n].forEach((value,i)=>view.setBigUint64(256+8+i*8,value,true));const receipt=decode(memory,(144n<<32n)|32n);if(receipt.words[12]!==5772n||receipt.escrow.revision!=="1")throw Error("minified actor receipt differs");
