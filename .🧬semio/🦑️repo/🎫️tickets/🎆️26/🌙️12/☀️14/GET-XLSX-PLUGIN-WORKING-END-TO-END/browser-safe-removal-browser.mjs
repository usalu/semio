import { chromium } from 'playwright';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const bundle=readFileSync(new URL('🗑️generated/browser-safe-removal.js',import.meta.url),'utf8');
const browser=await chromium.launch({executablePath:'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',headless:true,args:['--no-sandbox']});
try {
 const context=await browser.newContext();
 const page=await context.newPage();
 await page.route('https://fixture.invalid/**',route=>route.fulfill({status:200,contentType:'text/html',body:'<!doctype html><title>Ephemeral test</title>'}));
 await page.goto('https://fixture.invalid/'); await page.addScriptTag({content:bundle});
 const result=await page.evaluate(async()=>{
  const {browserFolderV1,browserDocumentKeyV1,BROWSER_DOCUMENT_CHANNEL,indexedDbDocumentRecordsV1}=globalThis.fixture;
  const records=indexedDbDocumentRecordsV1(indexedDB), path='/@browser/test', key=browserDocumentKeyV1(path,'one');
  const head={key,path,documentId:'one',format:1,bytes:3,savedAtMs:1};
  await records.commit(head,new TextEncoder().encode('one'));
  const folder=browserFolderV1({records,locks:navigator.locks,channel:{post(){},listen(){return ()=>{}}},now:()=>2});
  const snapshot=await folder.captureSavedCopy(key); if(!snapshot) throw new Error('capture failed');
  let release, acquired;const ready=new Promise(r=>acquired=r), held=new Promise(r=>release=r);
  const claim=navigator.locks.request(`${BROWSER_DOCUMENT_CHANNEL}:${key}`,async()=>{acquired();await held;});
  await ready;const locked=await folder.removeSavedCopy(snapshot);release();await claim;
  await records.commit(head,new TextEncoder().encode('two'));
  const changed=await folder.removeSavedCopy(snapshot), remaining=new TextDecoder().decode(await records.archive(key));
  await records.commit(head,new TextEncoder().encode('one'));
  const removed=await folder.removeSavedCopy(snapshot), absent=(await records.archive(key))===undefined;
  return {locked,changed,remaining,removed,absent};
 });
 assert.deepEqual(result,{locked:false,changed:false,remaining:'two',removed:true,absent:true});
 await context.close();console.log('Ephemeral Chromium verified actual IndexedDB atomic compare/remove and Web Locks');
} finally {await browser.close();}
