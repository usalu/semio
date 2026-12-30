const {spawnSync}=require('node:child_process');
const path=require('node:path');
const result=spawnSync(process.platform === 'win32' ? 'python' : 'python3',[path.join(__dirname,'pdf-full-casefold-check.py')],{stdio:'inherit'});
if(result.error)throw result.error;
process.exit(result.status ?? 1);
