// 🎯️ Update existing language-neutral media submit fixtures for the selector tag.
import {readFile,writeFile} from 'node:fs/promises';
import {join} from 'node:path';
const file=join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧪️tests/🧫️fixtures/🎬️media-export-wire/🔣️.json");
const data=JSON.parse(await readFile(file,'utf8'));
const expected={"submit":"2581808080808080100c706c61796261636b3a6f757406646f632dceb1818080808080801000","submitCheckpoint":"2581808080808080101373656d696f2e736e617073686f742e7061636b06646f632dceb18180808080808010010e636865636b706f696e742de6b8af"};
for(const name of ['submit','submitCheckpoint']){
 const row=data.commands[name];
 if(row.hex!==expected[name]||Buffer.from(row.bytes).toString('hex')!==row.hex||Object.hasOwn(row.fields,'selector'))throw Error('fixture anchor differs: '+name);
 row.bytes.push(0);row.hex+='00';row.fields.selector=null;
 if(Buffer.from(row.bytes).toString('hex')!==row.hex||row.bytes.at(-1)!==0)throw Error('selector fixture mismatch: '+name);
}
if(process.argv.includes('--apply'))await writeFile(file,JSON.stringify(data,null,2)+'\n');else console.log('validated both revised submit fixture byte arrays and hex; no files changed');
