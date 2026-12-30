import {readFileSync} from 'node:fs';
import {validateCommentsPaginationFixture} from './comments-pagination-evidence.mjs';
const [locale,journey,fixture]=process.argv.slice(2);if(!locale||!journey||!fixture||process.argv.length!==5)throw Error('usage: <en|de> <journey.json> <fixture.pdf>');
const rows=JSON.parse(readFileSync(journey,'utf8')),bytes=readFileSync(fixture);
if(!validateCommentsPaginationFixture(locale,rows,bytes))throw Error('invalid comments pagination evidence or fixture identity');
console.log(locale+' comments pagination evidence and fixture digest verified');
