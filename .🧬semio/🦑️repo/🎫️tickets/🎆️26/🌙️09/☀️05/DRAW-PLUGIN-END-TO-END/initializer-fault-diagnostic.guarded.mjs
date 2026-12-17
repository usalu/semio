import { readFile, writeFile, realpath } from 'node:fs/promises';
import { join } from 'node:path';
import { strict as assert } from 'node:assert';
const stage = await realpath(process.argv[2] || '');
assert.notEqual(stage, '/Users/ueli/Documents/semio', 'never instrument the live tree');
assert.notEqual(stage, '/Users/ueli/.lv/o/3f08/c/119fdbd10e38', 'never instrument the held checkout');
const base = '🧰️framework/🔨️modules/🧵️job/';
const edits = [["📬️outcome/📦️builder/⛽️staged/🦀️.rs"," pub fn staged_page_len(&self)->Option<usize>{"," #[doc(hidden)]\n pub fn staged_diagnostic(&self)->&'static str{if self.incoming.is_some(){\"incoming\"}else if let Some((_,_,length))=self.staged.as_ref(){if *length==0{\"write-empty\"}else{\"write-or-commit\"}}else if let Some(reservation)=self.reservation.as_ref(){if reservation.held{\"allocate\"}else{\"reserve-counter\"}}else{\"reserve-owner\"}}\n pub fn staged_page_len(&self)->Option<usize>{"],["📬️outcome/👷️worker/🦀️.rs","  let turn=if !builder.is_initialized(){builder.advance_initialization(cx)}else if builder.original()","  if std::env::var_os(\"SEMIO_INITIALIZER_FAULT_DIAGNOSTIC\").is_some(){use std::sync::atomic::{AtomicU64,Ordering};static SAMPLE:AtomicU64=AtomicU64::new(0);let n=SAMPLE.fetch_add(1,Ordering::Relaxed);if n%4096==0{eprintln!(\"worker-fault n={} initialized={} pages={} staged={} len={:?} granted={} grant={:?} progress={:?} yield={} cancel={}\",n,builder.is_initialized(),builder.original().map_or(0,|p|p.page_count()),builder.staged_diagnostic(),builder.staged_page_len(),semio_framework_job_payload::JobPayloadStep::payload_page_granted(cx),cx.retained_grant(),cx.retained_progress(),cx.should_yield(),cx.is_cancelled());}}\n  let turn=if !builder.is_initialized(){builder.advance_initialization(cx)}else if builder.original()"]];
const changes=[];
for(const [path,before,after] of edits){const file=join(stage,base,path);const source=await readFile(file,'utf8');assert.equal(source.split(before).length,2,'staged source drift: '+path);changes.push([file,source.replace(before,after)]);}
for(const [file,source] of changes) await writeFile(file,source);
